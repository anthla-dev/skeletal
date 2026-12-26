use std::iter::zip;

use common::limits::KB;
use pipe::Shared;

use crate::abi::{
    APPEND, Errno, Event, FileStatus, Kind, Preopened, Record, Subscription, Vector, clock, descriptor_status,
    directory_entry, event, file_status, occurred, right,
};
use crate::ending::Stop;
use crate::files::Node;
use crate::streams::OverTheLimit;
use crate::{Descriptor, Machine, Sandbox, close};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Halt {
    Refused(Errno),
    Stopped,
}

impl From<Errno> for Halt {
    fn from(error: Errno) -> Self {
        Self::Refused(error)
    }
}

type Call<T = ()> = Result<T, Halt>;

const PREOPENED_NAME: &[u8] = b".";
const LONGEST_PATH: u32 = 4096;
const MOST_DESCRIPTORS: usize = 1024;
const MOST_VECTORS: u32 = 1024;
const MOST_SUBSCRIPTIONS: u32 = 1024;
const RANDOM_AT_ONCE: u32 = 4 * KB;
const LOOK_AGAIN_NS: u64 = 1_000_000;

const FROM_START: u32 = 0;
const FROM_HERE: u32 = 1;
const FROM_END: u32 = 2;

#[derive(Debug, Clone, Copy)]
struct Buffer {
    at: u32,
    length: usize,
}

#[derive(Debug, Clone, Copy)]
enum Wanted {
    Time { steady: bool, until_ns: u64 },
    Read(u32),
    Write(u32),
}

impl<M: Machine, S: Shared> Sandbox<M, S> {
    fn put(&self, at: u32, bytes: &[u8]) -> Call {
        if self.machine.write_guest(at, bytes) { Ok(()) } else { Err(Errno::Fault.into()) }
    }

    fn put_record<const SIZE: usize>(&self, at: u32, record: Record<SIZE>) -> Call {
        self.put(at, record.bytes())
    }

    fn put_u32(&self, at: u32, value: usize) -> Call {
        self.put(at, &u32::try_from(value).unwrap_or(u32::MAX).to_le_bytes())
    }

    fn put_u64(&self, at: u32, value: u64) -> Call {
        self.put(at, &value.to_le_bytes())
    }

    fn get_record<const SIZE: usize>(&self, at: u32) -> Call<Record<SIZE>> {
        let mut record = Record::new();
        if self.machine.read_guest(at, record.bytes_mut()) { Ok(record) } else { Err(Errno::Fault.into()) }
    }

    fn get_path(&self, at: u32, length: u32) -> Call<String> {
        if length > LONGEST_PATH {
            return Err(Errno::NameTooLong.into());
        }
        let mut path = vec![0; length as usize];
        if !self.machine.read_guest(at, &mut path) {
            return Err(Errno::Fault.into());
        }
        String::from_utf8(path).map_err(|_| Errno::Invalid.into())
    }

    fn buffer(&self, vectors: u32, number: u32) -> Call<Buffer> {
        let at = number.checked_mul(8).and_then(|offset| vectors.checked_add(offset)).ok_or(Errno::Fault)?;
        let vector: Vector = self.get_record(at)?;
        Ok(Buffer {
            at: u32::from_le_bytes(vector.field::<0, _>()),
            length: u32::from_le_bytes(vector.field::<4, _>()) as usize,
        })
    }

    fn descriptor(&self, fd: u32) -> Result<&Descriptor<S>, Errno> {
        self.table.get(fd as usize).and_then(Option::as_ref).ok_or(Errno::BadDescriptor)
    }

    fn slot(&mut self, fd: u32) -> Result<&mut Descriptor<S>, Errno> {
        self.table.get_mut(fd as usize).and_then(Option::as_mut).ok_or(Errno::BadDescriptor)
    }

    fn directory(&self, fd: u32) -> Result<Node, Errno> {
        match self.descriptor(fd)? {
            Descriptor::Directory { node, .. } => Ok(*node),
            _ => Err(Errno::NotDirectory),
        }
    }

    fn file(&self, fd: u32) -> Result<Node, Errno> {
        match self.descriptor(fd)? {
            Descriptor::File { node, .. } => Ok(*node),
            Descriptor::Directory { .. } => Err(Errno::IsDirectory),
            _ => Err(Errno::CannotSeek),
        }
    }

    pub fn args_sizes_get(&self, count: u32, size: u32) -> Call {
        self.put_u32(count, self.args.len())?;
        self.put_u32(size, self.args.iter().map(|argument| argument.len() + 1).sum())
    }

    pub fn args_get(&self, pointers: u32, bytes: u32) -> Call {
        let mut at = bytes;
        for (number, argument) in (0..).zip(&self.args) {
            self.put(pointers.wrapping_add(4 * number), &at.to_le_bytes())?;
            let text = [argument.as_bytes(), b"\0"].concat();
            self.put(at, &text)?;
            at = at.wrapping_add(u32::try_from(text.len()).unwrap_or(0));
        }
        Ok(())
    }

    pub fn environ_sizes_get(&self, count: u32, size: u32) -> Call {
        self.put_u32(count, 0)?;
        self.put_u32(size, 0)
    }

    pub fn clock_res_get(&self, id: u32, out: u32) -> Call {
        let ns = match id {
            clock::WALL => 1_000_000,
            clock::STEADY | clock::PROCESS | clock::THREAD => 5000,
            _ => return Err(Errno::Invalid.into()),
        };
        self.put_u64(out, ns)
    }

    pub fn clock_time_get(&self, id: u32, out: u32) -> Call {
        let ns = match id {
            clock::WALL => self.machine.wall_clock_ns(),
            clock::STEADY | clock::PROCESS | clock::THREAD => self.machine.steady_clock_ns(),
            _ => return Err(Errno::Invalid.into()),
        };
        self.put_u64(out, ns)
    }

    pub fn random_get(&self, mut at: u32, mut left: u32) -> Call {
        let mut random = [0; RANDOM_AT_ONCE as usize];
        while left > 0 {
            let count = left.min(RANDOM_AT_ONCE);
            let part = random.get_mut(..count as usize).unwrap_or_default();
            self.machine.fill_random(part);
            self.put(at, part)?;
            at = at.wrapping_add(count);
            left -= count;
        }
        Ok(())
    }

    pub fn proc_exit(&mut self, code: i32) -> Halt {
        self.stop(Stop::Exit(code));
        Halt::Stopped
    }

    pub fn proc_raise(&mut self, signal: u32) -> Call {
        self.stop(Stop::Raised(signal));
        Err(Halt::Stopped)
    }

    pub fn fd_check(&self, fd: u32) -> Call {
        self.descriptor(fd)?;
        Ok(())
    }

    pub fn fd_close(&mut self, fd: u32) -> Call {
        let descriptor = self.table.get_mut(fd as usize).and_then(Option::take).ok_or(Errno::BadDescriptor)?;
        close(descriptor);
        Ok(())
    }

    pub fn fd_renumber(&mut self, from: u32, to: u32) -> Call {
        self.descriptor(from)?;
        self.descriptor(to)?;
        if from == to {
            return Ok(());
        }
        let moved = self.table.get_mut(from as usize).and_then(Option::take);
        if let Some(replaced) = self.table.get_mut(to as usize).and_then(|slot| std::mem::replace(slot, moved)) {
            close(replaced);
        }
        Ok(())
    }

    pub fn fd_fdstat_get(&self, fd: u32, out: u32) -> Call {
        let seekable = right::SEEK | right::TELL;
        let status = match *self.descriptor(fd)? {
            Descriptor::Directory { .. } => descriptor_status(false, right::EVERY, right::EVERY, Kind::Directory),
            Descriptor::File { readable, writable, append, .. } => {
                let reads = if readable { right::READ } else { 0 };
                let writes = if writable { right::WRITE } else { 0 };
                descriptor_status(append, seekable | reads | writes, 0, Kind::File)
            }
            Descriptor::PipeIn(_) => descriptor_status(false, right::READ, 0, Kind::File),
            Descriptor::Output | Descriptor::Errors | Descriptor::PipeOut(_) => {
                descriptor_status(false, right::WRITE, 0, Kind::File)
            }
        };
        self.put_record(out, status)
    }

    pub fn fd_fdstat_set_flags(&mut self, fd: u32, flags: u32) -> Call {
        if let Descriptor::File { append, .. } = self.slot(fd)? {
            *append = flags & APPEND != 0;
        }
        Ok(())
    }

    fn status_of(&self, node: Node) -> FileStatus {
        file_status(node.number(), self.files.kind(node), self.files.size(node))
    }

    pub fn fd_filestat_get(&self, fd: u32, out: u32) -> Call {
        let status = match *self.descriptor(fd)? {
            Descriptor::File { node, .. } | Descriptor::Directory { node, .. } => self.status_of(node),
            Descriptor::Output => file_status(0, Kind::File, self.output.total() as u64),
            Descriptor::Errors | Descriptor::PipeIn(_) | Descriptor::PipeOut(_) => file_status(0, Kind::File, 0),
        };
        self.put_record(out, status)
    }

    pub fn fd_filestat_set_size(&mut self, fd: u32, size: u64) -> Call {
        let node = self.writable_file(fd)?;
        Ok(self.files.resize(node, size)?)
    }

    pub fn fd_allocate(&mut self, fd: u32, offset: u64, length: u64) -> Call {
        let node = self.writable_file(fd)?;
        let end = offset.checked_add(length).ok_or(Errno::FileTooBig)?;
        Ok(self.files.resize(node, end.max(self.files.size(node)))?)
    }

    fn writable_file(&self, fd: u32) -> Result<Node, Errno> {
        match *self.descriptor(fd)? {
            Descriptor::File { node, writable: true, .. } => Ok(node),
            Descriptor::Directory { .. } => Err(Errno::IsDirectory),
            _ => Err(Errno::Invalid),
        }
    }

    pub fn fd_prestat_get(&self, fd: u32, out: u32) -> Call {
        let Descriptor::Directory { preopened: true, .. } = self.descriptor(fd)? else {
            return Err(Errno::BadDescriptor.into());
        };
        let length = u32::try_from(PREOPENED_NAME.len()).unwrap_or(0);
        self.put_record(out, Preopened::new().with::<4, _>(length.to_le_bytes()))
    }

    pub fn fd_prestat_dir_name(&self, fd: u32, at: u32, length: u32) -> Call {
        let Descriptor::Directory { preopened: true, .. } = self.descriptor(fd)? else {
            return Err(Errno::BadDescriptor.into());
        };
        if (length as usize) < PREOPENED_NAME.len() {
            return Err(Errno::NameTooLong.into());
        }
        self.put(at, PREOPENED_NAME)
    }

    pub fn fd_seek(&mut self, fd: u32, offset: i64, whence: u32, out: u32) -> Call {
        let node = self.file(fd)?;
        let size = self.files.size(node);
        let Descriptor::File { at, .. } = self.slot(fd)? else { return Err(Errno::CannotSeek.into()) };
        let base = match whence {
            FROM_START => 0,
            FROM_HERE => *at,
            FROM_END => size,
            _ => return Err(Errno::Invalid.into()),
        };
        *at = base.checked_add_signed(offset).ok_or(Errno::Invalid)?;
        let position = *at;
        self.put_u64(out, position)
    }

    pub fn fd_tell(&self, fd: u32, out: u32) -> Call {
        match *self.descriptor(fd)? {
            Descriptor::File { at, .. } => self.put_u64(out, at),
            _ => Err(Errno::CannotSeek.into()),
        }
    }

    fn read_file(&self, node: Node, mut at: u64, vectors: u32, count: u32) -> Call<usize> {
        let mut total = 0;
        for number in 0..count.min(MOST_VECTORS) {
            let buffer = self.buffer(vectors, number)?;
            let bytes = self.files.read(node, at, buffer.length)?;
            self.put(buffer.at, bytes)?;
            total += bytes.len();
            at += bytes.len() as u64;
            if bytes.len() < buffer.length {
                break;
            }
        }
        Ok(total)
    }

    pub fn fd_read(&mut self, fd: u32, vectors: u32, count: u32, out: u32) -> Call {
        let total = match *self.slot(fd)? {
            Descriptor::File { node, at, readable: true, .. } => {
                let total = self.read_file(node, at, vectors, count)?;
                if let Descriptor::File { at, .. } = self.slot(fd)? {
                    *at += total as u64;
                }
                total
            }
            Descriptor::PipeIn(_) => self.read_pipe(fd, vectors, count)?,
            Descriptor::Directory { .. } => return Err(Errno::IsDirectory.into()),
            _ => return Err(Errno::BadDescriptor.into()),
        };
        self.put_u32(out, total)
    }

    fn read_pipe(&mut self, fd: u32, vectors: u32, count: u32) -> Call<usize> {
        const AT_ONCE: usize = 64 * KB as usize;
        let mut total = 0;
        for number in 0..count.min(MOST_VECTORS) {
            let buffer = self.buffer(vectors, number)?;
            let part = self.scratch.first(buffer.length.min(AT_ONCE));
            let Some(Some(Descriptor::PipeIn(reader))) = self.table.get_mut(fd as usize) else {
                return Err(Errno::BadDescriptor.into());
            };
            let got = if total > 0 && !reader.is_ready() { 0 } else { reader.read(part) };
            if !self.machine.write_guest(buffer.at, part.get(..got).unwrap_or_default()) {
                return Err(Errno::Fault.into());
            }
            total += got;
            if got < buffer.length {
                break;
            }
        }
        Ok(total)
    }

    pub fn fd_pread(&self, fd: u32, vectors: u32, count: u32, offset: u64, out: u32) -> Call {
        let Descriptor::File { node, readable: true, .. } = *self.descriptor(fd)? else {
            return Err(self.file(fd).err().unwrap_or(Errno::BadDescriptor).into());
        };
        let total = self.read_file(node, offset, vectors, count)?;
        self.put_u32(out, total)
    }

    fn write_file(&mut self, node: Node, mut at: u64, vectors: u32, count: u32) -> Call<usize> {
        let mut total = 0;
        for number in 0..count.min(MOST_VECTORS) {
            let buffer = self.buffer(vectors, number)?;
            let room = self.files.room(node, at, buffer.length)?;
            if !self.machine.read_guest(buffer.at, room) {
                return Err(Errno::Fault.into());
            }
            total += buffer.length;
            at += buffer.length as u64;
        }
        Ok(total)
    }

    pub fn fd_write(&mut self, fd: u32, vectors: u32, count: u32, out: u32) -> Call {
        let total = match *self.slot(fd)? {
            Descriptor::File { node, at, writable: true, append, .. } => {
                let start = if append { self.files.size(node) } else { at };
                let total = self.write_file(node, start, vectors, count)?;
                if let Descriptor::File { at, .. } = self.slot(fd)? {
                    *at = start + total as u64;
                }
                total
            }
            Descriptor::Output => self.each_buffer(vectors, count, Self::print)?,
            Descriptor::Errors => self.each_buffer(vectors, count, Self::print_error)?,
            Descriptor::PipeOut(_) => self.each_buffer(vectors, count, |sandbox, buffer| sandbox.send(fd, buffer))?,
            _ => return Err(Errno::BadDescriptor.into()),
        };
        self.put_u32(out, total)
    }

    pub fn fd_pwrite(&mut self, fd: u32, vectors: u32, count: u32, offset: u64, out: u32) -> Call {
        let Descriptor::File { node, writable: true, .. } = *self.descriptor(fd)? else {
            return Err(self.file(fd).err().unwrap_or(Errno::BadDescriptor).into());
        };
        let total = self.write_file(node, offset, vectors, count)?;
        self.put_u32(out, total)
    }

    fn each_buffer(
        &mut self,
        vectors: u32,
        count: u32,
        mut write: impl FnMut(&mut Self, Buffer) -> Call,
    ) -> Call<usize> {
        let mut total = 0;
        for number in 0..count.min(MOST_VECTORS) {
            let buffer = self.buffer(vectors, number)?;
            if buffer.length > 0 {
                write(self, buffer)?;
            }
            total += buffer.length;
        }
        Ok(total)
    }

    fn print(&mut self, buffer: Buffer) -> Call {
        match self.output.add(buffer.length) {
            Ok(None) => Ok(()),
            Ok(Some(room)) => {
                if self.machine.read_guest(buffer.at, room) {
                    return Ok(());
                }
                self.output.drop_last(buffer.length);
                Err(Errno::Fault.into())
            }
            Err(OverTheLimit) => {
                self.stop(Stop::OutputLimit);
                Err(Halt::Stopped)
            }
        }
    }

    fn print_error(&mut self, buffer: Buffer) -> Call {
        let skipped = buffer.length.saturating_sub(self.errors.most());
        let start =
            u32::try_from(skipped).ok().and_then(|skipped| buffer.at.checked_add(skipped)).ok_or(Errno::Fault)?;
        let bytes = self.scratch.first(buffer.length - skipped);
        if !self.machine.read_guest(start, bytes) {
            return Err(Errno::Fault.into());
        }
        self.errors.push(bytes);
        Ok(())
    }

    fn send(&mut self, fd: u32, buffer: Buffer) -> Call {
        self.print(buffer)?;
        let bytes = self.scratch.first(buffer.length);
        if !self.machine.read_guest(buffer.at, bytes) {
            return Err(Errno::Fault.into());
        }
        if let Some(recorder) = &mut self.recorder {
            recorder.note(bytes);
        }
        let Some(Some(Descriptor::PipeOut(writer))) = self.table.get_mut(fd as usize) else {
            return Err(Errno::BadDescriptor.into());
        };
        writer.write(bytes).map_err(|_| Errno::BrokenPipe.into())
    }

    pub fn fd_readdir(&self, fd: u32, at: u32, length: u32, from: u64, out: u32) -> Call {
        let length = length as usize;
        let mut listed = Vec::new();
        let skipped = usize::try_from(from).unwrap_or(usize::MAX);
        for (number, (name, node)) in self.files.list(self.directory(fd)?)?.enumerate().skip(skipped) {
            let name_length = u32::try_from(name.len()).unwrap_or(0);
            let entry = directory_entry(number as u64 + 1, node.number(), name_length, self.files.kind(node));
            listed.extend_from_slice(entry.bytes());
            listed.extend_from_slice(name.as_bytes());
            if listed.len() >= length {
                break;
            }
        }
        listed.truncate(length);
        self.put(at, &listed)?;
        self.put_u32(out, listed.len())
    }

    pub fn path_open(
        &mut self,
        fd: u32,
        (path, path_length): (u32, u32),
        how: u32,
        rights: u64,
        flags: u32,
        out: u32,
    ) -> Call {
        let directory = self.directory(fd)?;
        let path = self.get_path(path, path_length)?;
        let free = self.table.iter().position(Option::is_none).unwrap_or(self.table.len());
        if free >= MOST_DESCRIPTORS {
            return Err(Errno::TooManyFiles.into());
        }
        let node = self.files.open(directory, &path, how)?;
        let writable = rights & right::WRITE != 0;
        let opened = match self.files.kind(node) {
            Kind::Directory if writable => return Err(Errno::IsDirectory.into()),
            Kind::Directory => Descriptor::Directory { node, preopened: false },
            Kind::File => Descriptor::File {
                node,
                at: 0,
                readable: rights & right::READ != 0,
                writable,
                append: flags & APPEND != 0,
            },
        };
        if let Some(slot) = self.table.get_mut(free) {
            *slot = Some(opened);
        } else {
            self.table.push(Some(opened));
        }
        self.put_u32(out, free)
    }

    pub fn path_filestat_get(&self, fd: u32, path: u32, path_length: u32, out: u32) -> Call {
        let node = self.files.find(self.directory(fd)?, &self.get_path(path, path_length)?)?;
        self.put_record(out, self.status_of(node))
    }

    pub fn path_check(&self, fd: u32, path: u32, path_length: u32) -> Call {
        self.files.find(self.directory(fd)?, &self.get_path(path, path_length)?)?;
        Ok(())
    }

    pub fn path_create_directory(&mut self, fd: u32, path: u32, path_length: u32) -> Call {
        let path = self.get_path(path, path_length)?;
        Ok(self.files.make_directory(self.directory(fd)?, &path)?)
    }

    pub fn path_remove_directory(&mut self, fd: u32, path: u32, path_length: u32) -> Call {
        let path = self.get_path(path, path_length)?;
        Ok(self.files.remove_directory(self.directory(fd)?, &path)?)
    }

    pub fn path_unlink_file(&mut self, fd: u32, path: u32, path_length: u32) -> Call {
        let path = self.get_path(path, path_length)?;
        Ok(self.files.unlink(self.directory(fd)?, &path)?)
    }

    pub fn path_link(&mut self, fd: u32, old: (u32, u32), new_fd: u32, new: (u32, u32)) -> Call {
        let (old, new) = (self.get_path(old.0, old.1)?, self.get_path(new.0, new.1)?);
        Ok(self.files.link(self.directory(fd)?, &old, self.directory(new_fd)?, &new)?)
    }

    pub fn path_rename(&mut self, fd: u32, old: (u32, u32), new_fd: u32, new: (u32, u32)) -> Call {
        let (old, new) = (self.get_path(old.0, old.1)?, self.get_path(new.0, new.1)?);
        Ok(self.files.rename(self.directory(fd)?, &old, self.directory(new_fd)?, &new)?)
    }

    fn now(&self, steady: bool) -> u64 {
        if steady { self.machine.steady_clock_ns() } else { self.machine.wall_clock_ns() }
    }

    fn wanted(&self, subscription: &Subscription) -> Call<Wanted> {
        let fd = u32::from_le_bytes(subscription.field::<16, _>());
        Ok(match subscription.field::<8, 1>() {
            [event::CLOCK] => {
                let steady = match fd {
                    clock::WALL => false,
                    clock::STEADY => true,
                    _ => return Err(Errno::Invalid.into()),
                };
                let timeout = u64::from_le_bytes(subscription.field::<24, _>());
                let absolute = u16::from_le_bytes(subscription.field::<40, _>()) & clock::ABSOLUTE != 0;
                Wanted::Time {
                    steady,
                    until_ns: if absolute { timeout } else { self.now(steady).saturating_add(timeout) },
                }
            }
            [event::READ] => Wanted::Read(fd),
            [event::WRITE] => Wanted::Write(fd),
            _ => return Err(Errno::Invalid.into()),
        })
    }

    fn has_occurred(&self, wanted: Wanted) -> Option<(Errno, u8)> {
        match wanted {
            Wanted::Time { steady, until_ns } => {
                (self.now(steady) >= until_ns).then_some((Errno::Success, event::CLOCK))
            }
            Wanted::Read(fd) => match self.descriptor(fd) {
                Ok(Descriptor::PipeIn(reader)) if !reader.is_ready() => None,
                found => Some((found.err().unwrap_or(Errno::Success), event::READ)),
            },
            Wanted::Write(fd) => Some((self.descriptor(fd).err().unwrap_or(Errno::Success), event::WRITE)),
        }
    }

    pub fn poll_oneoff(&self, subscriptions: u32, events: u32, count: u32, out: u32) -> Call {
        if count == 0 || count > MOST_SUBSCRIPTIONS {
            return Err(Errno::Invalid.into());
        }
        let mut asked = Vec::new();
        for number in 0..count {
            let subscription: Subscription = self.get_record(subscriptions.wrapping_add(48 * number))?;
            asked.push((subscription.field::<0, 8>(), self.wanted(&subscription)?));
        }
        let occurred_now = || -> Vec<Event> {
            let occurred_one = |&(user_data, wanted): &([u8; 8], Wanted)| {
                self.has_occurred(wanted).map(|(error, kind)| occurred(user_data, error, kind))
            };
            asked.iter().filter_map(occurred_one).collect()
        };
        let watches_a_pipe = asked.iter().any(|(_, wanted)| matches!(wanted, Wanted::Read(_)));
        let mut found = occurred_now();
        while found.is_empty() {
            let left = asked.iter().filter_map(|&(_, wanted)| match wanted {
                Wanted::Time { steady, until_ns } => Some(until_ns.saturating_sub(self.now(steady))),
                Wanted::Read(_) | Wanted::Write(_) => None,
            });
            let left = left.min().unwrap_or(LOOK_AGAIN_NS);
            self.machine.sleep_ns(if watches_a_pipe { left.min(LOOK_AGAIN_NS) } else { left });
            found = occurred_now();
        }
        for (number, event) in zip(0.., &found) {
            self.put(events.wrapping_add(32 * number), event.bytes())?;
        }
        self.put_u32(out, found.len())
    }
}
