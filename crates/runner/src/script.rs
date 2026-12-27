use sandbox::{Host, Machine, Said};

#[link(wasm_import_module = "script")]
unsafe extern "C" {
    #[link_name = "readProgram"]
    fn read_program(at: u32, into: *mut u8, length: usize) -> bool;
    #[link_name = "writeProgram"]
    fn write_program(at: u32, from: *const u8, length: usize) -> bool;
    #[link_name = "memoryBytes"]
    safe fn memory_bytes() -> f64;
    #[link_name = "growMemory"]
    safe fn grow_memory(pages: u32) -> bool;
    #[link_name = "global"]
    fn global(name: *const u8, length: usize) -> i32;
    #[link_name = "setGlobal"]
    fn set_global(name: *const u8, length: usize, value: i32);
    #[link_name = "callWhenOutOfFuel"]
    fn call_when_out_of_fuel(table: *const u8, length: usize);

    #[link_name = "wallClockMs"]
    safe fn wall_clock_ms() -> f64;
    #[link_name = "steadyClockMs"]
    pub(crate) safe fn steady_clock_ms() -> f64;
    #[link_name = "sleepMs"]
    safe fn sleep_ms(ms: f64);
    #[link_name = "fillRandom"]
    fn fill_random(into: *mut u8, length: usize);

    #[link_name = "putTrace"]
    pub(crate) safe fn put_trace();
    #[link_name = "enclose"]
    fn enclose(bytes: *const u8, length: usize);
    #[link_name = "tell"]
    fn tell(said: *const u8, length: usize);
}

const NS_IN_A_MS: f64 = 1e6;

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn nanoseconds(ms: f64) -> u64 {
    (ms * NS_IN_A_MS) as u64
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Script;

impl Machine for Script {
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

impl Host for Script {
    fn memory_bytes(&self) -> f64 {
        memory_bytes()
    }

    fn grow_memory(&self, pages: u32) -> bool {
        grow_memory(pages)
    }

    fn global(&self, name: &str) -> i32 {
        unsafe { global(name.as_ptr(), name.len()) }
    }

    fn set_global(&self, name: &str, value: i32) {
        unsafe { set_global(name.as_ptr(), name.len(), value) }
    }

    fn call_when_out_of_fuel(&self, table: &str) {
        unsafe { call_when_out_of_fuel(table.as_ptr(), table.len()) }
    }

    fn tell(&self, said: &Said, enclosed: &[&[u8]]) {
        for bytes in enclosed {
            unsafe { enclose(bytes.as_ptr(), bytes.len()) }
        }
        let said = door::to_json(said);
        unsafe { tell(said.as_ptr(), said.len()) }
    }
}
