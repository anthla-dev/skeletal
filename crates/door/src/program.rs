use std::arch::wasm32::unreachable;

use system::{Errno, Halt, Machine};

#[link(wasm_import_module = "script")]
unsafe extern "C" {
    #[link_name = "readProgram"]
    fn read_program(at: u32, into: *mut u8, length: usize) -> bool;
    #[link_name = "writeProgram"]
    fn write_program(at: u32, from: *const u8, length: usize) -> bool;
    #[link_name = "wallClockMs"]
    safe fn wall_clock_ms() -> f64;
    #[link_name = "steadyClockMs"]
    safe fn read_steady_clock_ms() -> f64;
    #[link_name = "sleepMs"]
    safe fn sleep_ms(ms: f64);
    #[link_name = "fillRandom"]
    fn fill_random(into: *mut u8, length: usize);
}

const NS_IN_A_MS: f64 = 1e6;

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn nanoseconds(ms: f64) -> u64 {
    (ms * NS_IN_A_MS) as u64
}

pub fn steady_clock_ms() -> f64 {
    read_steady_clock_ms()
}

#[derive(Debug, Clone, Copy)]
pub struct Program;

impl Machine for Program {
    fn read_guest(&self, at: u32, into: &mut [u8]) -> bool {
        unsafe { read_program(at, into.as_mut_ptr(), into.len()) }
    }

    fn write_guest(&self, at: u32, from: &[u8]) -> bool {
        unsafe { write_program(at, from.as_ptr(), from.len()) }
    }

    fn wall_clock_ns(&self) -> u64 {
        nanoseconds(wall_clock_ms())
    }

    fn steady_clock_ns(&self) -> u64 {
        nanoseconds(steady_clock_ms())
    }

    fn fill_random(&self, into: &mut [u8]) {
        unsafe { fill_random(into.as_mut_ptr(), into.len()) }
    }

    fn sleep_ns(&self, ns: u64) {
        #[expect(clippy::cast_precision_loss)]
        sleep_ms(ns as f64 / NS_IN_A_MS);
    }
}

pub fn stop_program() -> ! {
    unreachable()
}

pub fn answer(done: Option<Result<(), Halt>>) -> u32 {
    match done {
        Some(Ok(())) => Errno::Success as u32,
        Some(Err(Halt::Refused(error))) => error as u32,
        Some(Err(Halt::Stopped)) => stop_program(),
        None => Errno::NotSupported as u32,
    }
}

#[macro_export]
macro_rules! system_calls {
    ($with:ident) => {
        $crate::system_calls! { $with:
            args_get(pointers: u32, bytes: u32) system => system.args_get(pointers, bytes);
            args_sizes_get(count: u32, size: u32) system => system.args_sizes_get(count, size);
            environ_get(_pointers: u32, _bytes: u32) _system => Ok(());
            environ_sizes_get(count: u32, size: u32) system => system.environ_sizes_get(count, size);
            clock_res_get(id: u32, out: u32) system => system.clock_res_get(id, out);
            clock_time_get(id: u32, _precision: u64, out: u32) system => system.clock_time_get(id, out);
            random_get(at: u32, length: u32) system => system.random_get(at, length);
            sched_yield() _system => Ok(());
            proc_raise(signal: u32) system => system.proc_raise(signal);
            poll_oneoff(asked: u32, events: u32, count: u32, out: u32) system =>
                system.poll_oneoff(asked, events, count, out);

            fd_advise(fd: u32, _offset: u64, _length: u64, _advice: u32) system => system.fd_check(fd);
            fd_allocate(fd: u32, offset: u64, length: u64) system => system.fd_allocate(fd, offset, length);
            fd_close(fd: u32) system => system.fd_close(fd);
            fd_datasync(fd: u32) system => system.fd_check(fd);
            fd_sync(fd: u32) system => system.fd_check(fd);
            fd_fdstat_get(fd: u32, out: u32) system => system.fd_fdstat_get(fd, out);
            fd_fdstat_set_flags(fd: u32, flags: u32) system => system.fd_fdstat_set_flags(fd, flags);
            fd_fdstat_set_rights(fd: u32, _rights: u64, _inherited: u64) system => system.fd_check(fd);
            fd_filestat_get(fd: u32, out: u32) system => system.fd_filestat_get(fd, out);
            fd_filestat_set_size(fd: u32, size: u64) system => system.fd_filestat_set_size(fd, size);
            fd_filestat_set_times(fd: u32, _access: u64, _change: u64, _flags: u32) system =>
                system.fd_check(fd);
            fd_pread(fd: u32, vectors: u32, count: u32, offset: u64, out: u32) system =>
                system.fd_pread(fd, vectors, count, offset, out);
            fd_prestat_get(fd: u32, out: u32) system => system.fd_prestat_get(fd, out);
            fd_prestat_dir_name(fd: u32, at: u32, length: u32) system =>
                system.fd_prestat_dir_name(fd, at, length);
            fd_pwrite(fd: u32, vectors: u32, count: u32, offset: u64, out: u32) system =>
                system.fd_pwrite(fd, vectors, count, offset, out);
            fd_read(fd: u32, vectors: u32, count: u32, out: u32) system =>
                system.fd_read(fd, vectors, count, out);
            fd_readdir(fd: u32, at: u32, length: u32, from: u64, out: u32) system =>
                system.fd_readdir(fd, at, length, from, out);
            fd_renumber(from: u32, to: u32) system => system.fd_renumber(from, to);
            fd_seek(fd: u32, offset: i64, whence: u32, out: u32) system => system.fd_seek(fd, offset, whence, out);
            fd_tell(fd: u32, out: u32) system => system.fd_tell(fd, out);
            fd_write(fd: u32, vectors: u32, count: u32, out: u32) system =>
                system.fd_write(fd, vectors, count, out);

            path_create_directory(fd: u32, path: u32, length: u32) system =>
                system.path_create_directory(fd, path, length);
            path_filestat_get(fd: u32, _flags: u32, path: u32, length: u32, out: u32) system =>
                system.path_filestat_get(fd, path, length, out);
            path_filestat_set_times(
                fd: u32, _lookup: u32, path: u32, length: u32, _access: u64, _change: u64, _flags: u32
            ) system => system.path_check(fd, path, length);
            path_link(
                fd: u32, _lookup: u32, old: u32, old_length: u32, new_fd: u32, new: u32, new_length: u32
            ) system => system.path_link(fd, (old, old_length), new_fd, (new, new_length));
            path_open(
                fd: u32, _lookup: u32, path: u32, length: u32, how: u32, rights: u64, _inherited: u64, flags: u32, out: u32
            ) system => system.path_open(fd, (path, length), how, rights, flags, out);
            path_readlink(
                fd: u32, path: u32, length: u32, _into: u32, _most: u32, _out: u32
            ) system => system.path_check(fd, path, length).and(Err($crate::Errno::Invalid.into()));
            path_remove_directory(fd: u32, path: u32, length: u32) system =>
                system.path_remove_directory(fd, path, length);
            path_rename(fd: u32, old: u32, old_length: u32, new_fd: u32, new: u32, new_length: u32) system =>
                system.path_rename(fd, (old, old_length), new_fd, (new, new_length));
            path_symlink(
                _old: u32, _old_length: u32, fd: u32, _new: u32, _new_length: u32
            ) system => system.fd_check(fd).and(Err($crate::Errno::NotSupported.into()));
            path_unlink_file(fd: u32, path: u32, length: u32) system =>
                system.path_unlink_file(fd, path, length);

            sock_accept(fd: u32, _flags: u32, _out: u32) system =>
                system.fd_check(fd).and(Err($crate::Errno::NotASocket.into()));
            sock_recv(
                fd: u32, _vectors: u32, _count: u32, _flags: u32, _read: u32, _out: u32
            ) system => system.fd_check(fd).and(Err($crate::Errno::NotASocket.into()));
            sock_send(fd: u32, _vectors: u32, _count: u32, _flags: u32, _out: u32) system =>
                system.fd_check(fd).and(Err($crate::Errno::NotASocket.into()));
            sock_shutdown(fd: u32, _how: u32) system =>
                system.fd_check(fd).and(Err($crate::Errno::NotASocket.into()));
        }

        #[unsafe(export_name = "wasi.proc_exit")]
        extern "C" fn proc_exit(code: i32) -> ! {
            $with(|system| system.proc_exit(code));
            $crate::stop_program()
        }
    };
    ($with:ident: $($function:ident($($argument:ident: $kind:ty),*) $system:ident => $act:expr;)*) => {$(
        #[unsafe(export_name = concat!("wasi.", stringify!($function)))]
        extern "C" fn $function($($argument: $kind),*) -> u32 {
            $crate::answer($with(|$system| $act))
        }
    )*};
}
