use door::Program;
use sandbox::{Host, Said};

#[link(wasm_import_module = "script")]
unsafe extern "C" {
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

    #[link_name = "putTrace"]
    pub(crate) safe fn put_trace();
    #[link_name = "enclose"]
    fn enclose(bytes: *const u8, length: usize);
    #[link_name = "tell"]
    fn tell(said: *const u8, length: usize);
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Script;

impl Host for Script {
    type Machine = Program;

    fn machine(&self) -> Program {
        Program
    }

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

    fn tell(&self, said: &Said<&str>, enclosed: &[&[u8]]) {
        for bytes in enclosed {
            unsafe { enclose(bytes.as_ptr(), bytes.len()) }
        }
        let said = door::to_json(said);
        unsafe { tell(said.as_ptr(), said.len()) }
    }
}
