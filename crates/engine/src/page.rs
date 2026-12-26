use pipe::{Shared, Word};
use sandbox::Machine;

#[link(wasm_import_module = "page")]
unsafe extern "C" {
    #[link_name = "failed"]
    fn failed(message: *const u8, length: usize) -> !;

    #[link_name = "readProgram"]
    fn read_program(at: u32, into: *mut u8, length: usize) -> bool;
    #[link_name = "writeProgram"]
    fn write_program(at: u32, from: *const u8, length: usize) -> bool;
    #[link_name = "fillRandom"]
    fn fill_random(into: *mut u8, length: usize);
    #[link_name = "wallClockMs"]
    safe fn wall_clock_ms() -> f64;
    #[link_name = "steadyClockMs"]
    pub(crate) safe fn steady_clock_ms() -> f64;
    #[link_name = "sleepMs"]
    safe fn sleep_ms(ms: f64);
    #[link_name = "noteSample"]
    pub(crate) safe fn note_sample();

    #[link_name = "sharedSize"]
    safe fn shared_size(memory: u32) -> u32;
    #[link_name = "sharedLoad"]
    safe fn shared_load(memory: u32, word: u32) -> u32;
    #[link_name = "sharedStore"]
    safe fn shared_store(memory: u32, word: u32, value: u32);
    #[link_name = "sharedAdd"]
    safe fn shared_add(memory: u32, word: u32, value: u32) -> u32;
    #[link_name = "sharedSleep"]
    safe fn shared_sleep(memory: u32, word: u32, value: u32);
    #[link_name = "sharedWake"]
    safe fn shared_wake(memory: u32, word: u32);
    #[link_name = "sharedRead"]
    fn shared_read(memory: u32, at: u32, into: *mut u8, length: usize);
    #[link_name = "sharedWrite"]
    fn shared_write(memory: u32, at: u32, from: *const u8, length: usize);
}

pub(crate) fn report_panics() {
    std::panic::set_hook(Box::new(|panic| {
        let message = panic.to_string();
        unsafe { failed(message.as_ptr(), message.len()) }
    }));
}

const NS_IN_A_MS: f64 = 1e6;

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn nanoseconds(ms: f64) -> u64 {
    (ms * NS_IN_A_MS) as u64
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Program;

impl Machine for Program {
    fn read_guest(&self, at: u32, into: &mut [u8]) -> bool {
        into.is_empty() || unsafe { read_program(at, into.as_mut_ptr(), into.len()) }
    }

    fn write_guest(&self, at: u32, from: &[u8]) -> bool {
        from.is_empty() || unsafe { write_program(at, from.as_ptr(), from.len()) }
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

#[derive(Debug, Clone, Copy)]
pub(crate) struct SharedMemory(pub(crate) u32);

impl Shared for SharedMemory {
    fn size(&self) -> u32 {
        shared_size(self.0)
    }

    fn load(&self, word: Word) -> u32 {
        shared_load(self.0, word.index())
    }

    fn store(&self, word: Word, value: u32) {
        shared_store(self.0, word.index(), value);
    }

    fn add(&self, word: Word, value: u32) -> u32 {
        shared_add(self.0, word.index(), value)
    }

    fn sleep_while(&self, word: Word, value: u32) {
        shared_sleep(self.0, word.index(), value);
    }

    fn wake(&self, word: Word) {
        shared_wake(self.0, word.index());
    }

    fn read(&self, at: u32, into: &mut [u8]) {
        unsafe { shared_read(self.0, at, into.as_mut_ptr(), into.len()) }
    }

    fn write(&self, at: u32, from: &[u8]) {
        unsafe { shared_write(self.0, at, from.as_ptr(), from.len()) }
    }
}
