use crate::shared::{Shared, WORD_BYTES, Word};

const WRITTEN: Word = Word(0);
const READ: Word = Word(1);
const WRITER_CLOSED: Word = Word(2);
const READER_CLOSED: Word = Word(3);
const READER_WAITS: Word = Word(4);
const WRITER_WAITS: Word = Word(5);
const NEWS_FOR_READER: Word = Word(6);
const NEWS_FOR_WRITER: Word = Word(7);
const HEADER: u32 = 8 * WORD_BYTES;

const CAPACITY: u32 = 64 * 1024;

pub const PIPE_BYTES: u32 = HEADER + CAPACITY;

const _: () = assert!(CAPACITY.is_power_of_two());

#[derive(Debug)]
struct Ring<S> {
    memory: S,
    capacity: u32,
}

impl<S: Shared> Ring<S> {
    fn new(memory: S) -> Self {
        let room = memory.size().saturating_sub(HEADER);
        Self { capacity: if room.is_power_of_two() { room } else { room.next_power_of_two() / 2 }, memory }
    }

    fn tell(&self, news: Word) {
        self.memory.add(news, 1);
        self.memory.wake(news);
    }

    fn sleep(&self, waits: Word, news: Word, seen: u32) {
        self.memory.store(waits, 1);
        self.memory.sleep_while(news, seen);
        self.memory.store(waits, 0);
    }

    fn place(&self, position: u32) -> (u32, usize) {
        let at = position & (self.capacity - 1);
        (HEADER + at, (self.capacity - at) as usize)
    }

    fn copy_in(&self, position: u32, bytes: &[u8]) {
        let (at, before_the_end) = self.place(position);
        let (first, rest) = bytes.split_at_checked(before_the_end).unwrap_or((bytes, &[]));
        self.memory.write(at, first);
        if !rest.is_empty() {
            self.memory.write(HEADER, rest);
        }
    }

    fn copy_out(&self, position: u32, into: &mut [u8]) {
        let (at, before_the_end) = self.place(position);
        let (first, rest) = into.split_at_mut(before_the_end.min(into.len()));
        self.memory.read(at, first);
        if !rest.is_empty() {
            self.memory.read(HEADER, rest);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReaderGone;

#[derive(Debug)]
pub struct Writer<S> {
    ring: Ring<S>,
    written: u32,
}

#[derive(Debug)]
pub struct Reader<S> {
    ring: Ring<S>,
    read: u32,
}

#[derive(Debug)]
pub struct Observer<S> {
    ring: Ring<S>,
}

pub fn open<S: Shared>(writer: S, reader: S) -> (Writer<S>, Reader<S>) {
    (Writer::new(writer), Reader::new(reader))
}

impl<S: Shared> Writer<S> {
    pub fn new(memory: S) -> Self {
        Self { ring: Ring::new(memory), written: 0 }
    }

    pub fn write(&mut self, mut bytes: &[u8]) -> Result<(), ReaderGone> {
        let ring = &self.ring;
        while !bytes.is_empty() {
            let news = ring.memory.load(NEWS_FOR_WRITER);
            if ring.memory.load(READER_CLOSED) != 0 {
                return Err(ReaderGone);
            }
            let free = ring.capacity - self.written.wrapping_sub(ring.memory.load(READ));
            if free == 0 {
                ring.sleep(WRITER_WAITS, NEWS_FOR_WRITER, news);
                continue;
            }
            let (now, later) = bytes.split_at_checked(free as usize).unwrap_or((bytes, &[]));
            ring.copy_in(self.written, now);
            self.written = self.written.wrapping_add(u32::try_from(now.len()).unwrap_or(free));
            ring.memory.store(WRITTEN, self.written);
            ring.tell(NEWS_FOR_READER);
            bytes = later;
        }
        Ok(())
    }

    pub fn close(self) {
        self.ring.memory.store(WRITER_CLOSED, 1);
        self.ring.tell(NEWS_FOR_READER);
    }
}

impl<S: Shared> Reader<S> {
    pub fn new(memory: S) -> Self {
        Self { ring: Ring::new(memory), read: 0 }
    }

    pub fn is_ready(&self) -> bool {
        let memory = &self.ring.memory;
        memory.load(WRITER_CLOSED) != 0 || memory.load(WRITTEN) != self.read
    }

    pub fn read(&mut self, into: &mut [u8]) -> usize {
        let ring = &self.ring;
        while !into.is_empty() {
            let news = ring.memory.load(NEWS_FOR_READER);
            let closed = ring.memory.load(WRITER_CLOSED) != 0;
            let ready = ring.memory.load(WRITTEN).wrapping_sub(self.read) as usize;
            if ready > 0 {
                let count = ready.min(into.len());
                ring.copy_out(self.read, into.get_mut(..count).unwrap_or_default());
                self.read = self.read.wrapping_add(u32::try_from(count).unwrap_or(0));
                ring.memory.store(READ, self.read);
                ring.tell(NEWS_FOR_WRITER);
                return count;
            }
            if closed {
                break;
            }
            ring.sleep(READER_WAITS, NEWS_FOR_READER, news);
        }
        0
    }

    pub fn close(self) {
        self.ring.memory.store(READER_CLOSED, 1);
        self.ring.tell(NEWS_FOR_WRITER);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct State {
    written: u32,
    read: u32,
    capacity: u32,
    reader_waits: bool,
    writer_waits: bool,
}

impl State {
    fn starves_its_reader(&self) -> bool {
        self.reader_waits && self.written == self.read
    }

    fn blocks_its_writer(&self) -> bool {
        self.writer_waits && self.written.wrapping_sub(self.read) == self.capacity
    }
}

impl<S: Shared> Observer<S> {
    pub fn new(memory: S) -> Self {
        Self { ring: Ring::new(memory) }
    }

    fn state(&self) -> State {
        let memory = &self.ring.memory;
        State {
            written: memory.load(WRITTEN),
            read: memory.load(READ),
            capacity: self.ring.capacity,
            reader_waits: memory.load(READER_WAITS) != 0,
            writer_waits: memory.load(WRITER_WAITS) != 0,
        }
    }

    pub fn close_writer(self) {
        Writer { ring: self.ring, written: 0 }.close();
    }

    pub fn close_reader(self) {
        Reader { ring: self.ring, read: 0 }.close();
    }
}

#[derive(Debug)]
pub struct Watcher<S> {
    pipes: [Observer<S>; 2],
    before: [State; 2],
}

impl<S: Shared> Watcher<S> {
    pub fn new(to_interactor: S, to_program: S) -> Self {
        let pipes = [Observer::new(to_interactor), Observer::new(to_program)];
        Self { before: pipes.each_ref().map(Observer::state), pipes }
    }

    pub fn finds_them_stuck(&mut self) -> bool {
        let after = self.pipes.each_ref().map(Observer::state);
        are_stuck(std::mem::replace(&mut self.before, after), after)
    }
}

fn are_stuck(before: [State; 2], after: [State; 2]) -> bool {
    let [there, back] = after;
    let one_waits = back.starves_its_reader() || there.blocks_its_writer();
    let other_waits = there.starves_its_reader() || back.blocks_its_writer();
    before == after && one_waits && other_waits
}

#[cfg(test)]
mod tests {
    use super::*;

    const IDLE: State = State { written: 3, read: 3, capacity: 8, reader_waits: false, writer_waits: false };

    #[test]
    fn two_programs_are_stuck_only_when_both_wait_and_nothing_moves() {
        let starving = State { reader_waits: true, ..IDLE };
        let full = State { written: 11, writer_waits: true, ..IDLE };
        let stuck = |now: [State; 2]| are_stuck(now, now);
        assert!(stuck([starving, starving]));
        assert!(stuck([full, full]));
        assert!(!stuck([starving, IDLE]));
        assert!(!stuck([IDLE, starving]));
        assert!(!stuck([starving, full]));
        assert!(!are_stuck([starving, starving], [State { written: 4, read: 4, ..starving }, starving]));
    }

    #[test]
    fn a_program_that_was_not_waiting_a_moment_ago_may_have_just_asked() {
        let starving = State { reader_waits: true, ..IDLE };
        let full = State { written: 11, writer_waits: true, ..IDLE };
        let filling = State { writer_waits: false, ..full };
        assert!(!are_stuck([starving, IDLE], [starving, starving]));
        assert!(!are_stuck([IDLE, starving], [starving, starving]));
        assert!(!are_stuck([full, filling], [full, full]));
    }

    #[test]
    fn a_reader_with_something_to_read_is_only_slow_to_wake() {
        let starving = State { reader_waits: true, ..IDLE };
        let waking = State { written: 4, ..starving };
        assert!(!are_stuck([waking, starving], [waking, starving]));
        let drained = State { written: 10, writer_waits: true, ..IDLE };
        assert!(!are_stuck([drained, drained], [drained, drained]));
    }
}
