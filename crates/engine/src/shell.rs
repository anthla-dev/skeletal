use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use door::{json, letters, text, texts};
use terminal::{Host, Shell};

use crate::text::reply_from;

#[link(wasm_import_module = "script")]
unsafe extern "C" {
    #[link_name = "steadyClockMs"]
    safe fn steady_clock_ms() -> f64;
    #[link_name = "terminalWrite"]
    fn terminal_write(host: u32, text: *const u8, length: usize);
    #[link_name = "terminalClear"]
    safe fn terminal_clear(host: u32);
    #[link_name = "terminalColumns"]
    safe fn terminal_columns(host: u32) -> usize;
    #[link_name = "terminalSource"]
    safe fn terminal_source(host: u32);
    #[link_name = "terminalFile"]
    fn terminal_file(host: u32, name: *const u8, name_length: usize) -> bool;
    #[link_name = "terminalFileNames"]
    safe fn terminal_file_names(host: u32);
    #[link_name = "terminalAllowsName"]
    fn terminal_allows_name(host: u32, name: *const u8, name_length: usize) -> bool;
    #[link_name = "terminalIsCode"]
    fn terminal_is_code(host: u32, name: *const u8, name_length: usize) -> bool;
    #[link_name = "terminalRoom"]
    fn terminal_room(host: u32, name: *const u8, name_length: usize) -> usize;
    #[link_name = "terminalSetFile"]
    fn terminal_set_file(host: u32, name: *const u8, name_length: usize, text: *const u8, length: usize);
    #[link_name = "terminalRemoveFile"]
    fn terminal_remove_file(host: u32, name: *const u8, name_length: usize);
    #[link_name = "terminalOpenFile"]
    fn terminal_open_file(host: u32, name: *const u8, name_length: usize);
    #[link_name = "terminalCompileCommand"]
    safe fn terminal_compile_command(host: u32);
    #[link_name = "terminalAsk"]
    fn terminal_ask(
        host: u32,
        question: u32,
        compiler: *const u8,
        compiler_length: usize,
        body: *const u8,
        length: usize,
    );
    #[link_name = "terminalCancel"]
    safe fn terminal_cancel(host: u32, question: u32);
}

struct Page(u32);

impl Host for Page {
    fn write(&self, text: &str) {
        unsafe { terminal_write(self.0, text.as_ptr(), text.len()) }
    }

    fn clear_screen(&self) {
        terminal_clear(self.0);
    }

    fn columns(&self) -> usize {
        terminal_columns(self.0)
    }

    fn now_ms(&self) -> f64 {
        steady_clock_ms()
    }

    fn source(&self) -> String {
        terminal_source(self.0);
        let [source] = texts();
        source
    }

    fn file(&self, name: &str) -> Option<String> {
        let is_found = unsafe { terminal_file(self.0, name.as_ptr(), name.len()) };
        is_found.then(|| {
            let [contents] = texts();
            contents
        })
    }

    fn file_names(&self) -> Vec<String> {
        terminal_file_names(self.0);
        let [names] = letters();
        json(&names)
    }

    fn allows_name(&self, name: &str) -> bool {
        unsafe { terminal_allows_name(self.0, name.as_ptr(), name.len()) }
    }

    fn is_code(&self, name: &str) -> bool {
        unsafe { terminal_is_code(self.0, name.as_ptr(), name.len()) }
    }

    fn room_for(&self, name: &str) -> usize {
        unsafe { terminal_room(self.0, name.as_ptr(), name.len()) }
    }

    fn set_file(&self, name: &str, text: &str) {
        unsafe { terminal_set_file(self.0, name.as_ptr(), name.len(), text.as_ptr(), text.len()) }
    }

    fn remove_file(&self, name: &str) {
        unsafe { terminal_remove_file(self.0, name.as_ptr(), name.len()) }
    }

    fn open_file(&self, name: &str) {
        unsafe { terminal_open_file(self.0, name.as_ptr(), name.len()) }
    }

    fn compile_command(&self) -> String {
        terminal_compile_command(self.0);
        let [command] = texts();
        command
    }

    fn ask(&self, question: u32, compiler: &str, body: &str) {
        unsafe {
            terminal_ask(self.0, question, compiler.as_ptr(), compiler.len(), body.as_ptr(), body.len());
        }
    }

    fn cancel(&self, question: u32) {
        terminal_cancel(self.0, question);
    }
}

thread_local! {
    static SHELLS: RefCell<BTreeMap<u32, Rc<Shell>>> = const { RefCell::new(BTreeMap::new()) };
}

fn with(host: u32, act: impl FnOnce(&Shell)) {
    let shell = SHELLS.with_borrow(|shells| shells.get(&host).cloned());
    if let Some(shell) = shell {
        act(&shell);
    }
}

#[unsafe(export_name = "openShell")]
extern "C" fn open_shell(host: u32) {
    let [modifier_key] = texts();
    let shell = Rc::new(Shell::start(Page(host), modifier_key));
    SHELLS.with_borrow_mut(|shells| shells.insert(host, shell));
}

#[unsafe(export_name = "shellReceive")]
extern "C" fn shell_receive(host: u32) {
    let [data] = texts();
    with(host, |shell| shell.receive(&data));
}

#[unsafe(export_name = "shellTypeCompileCommand")]
extern "C" fn shell_type_compile_command(host: u32) {
    with(host, Shell::type_compile_command);
}

#[unsafe(export_name = "shellTypeTestCommand")]
extern "C" fn shell_type_test_command(host: u32) {
    with(host, Shell::type_test_command);
}

#[unsafe(export_name = "shellClear")]
extern "C" fn shell_clear(host: u32) {
    with(host, Shell::clear);
}

#[unsafe(export_name = "shellStop")]
extern "C" fn shell_stop(host: u32) {
    with(host, Shell::stop);
}

#[unsafe(export_name = "shellNewProblem")]
extern "C" fn shell_new_problem(host: u32) {
    with(host, Shell::new_problem);
}

#[unsafe(export_name = "shellAnswer")]
extern "C" fn shell_answer(host: u32, question: u32, status: u16) {
    let [body] = letters();
    with(host, |shell| shell.answer(question, reply_from(status, text(body))));
}
