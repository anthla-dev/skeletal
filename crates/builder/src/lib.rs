#![cfg(target_family = "wasm")]
#![expect(unsafe_code, reason = "JavaScript takes exported names")]

use std::cell::RefCell;

use door::{NONE, Program, json, letters, reply, reply_json, system_calls, text};
use pipe::Shared;
use system::Plumbing;
use toolchain::{Build, End, Toolbox};

type System = system::System<Program, &'static dyn Shared>;

thread_local! {
    static TOOLBOX: RefCell<Toolbox> = RefCell::default();
    static BUILD: RefCell<Option<Build>> = const { RefCell::new(None) };
    static SYSTEM: RefCell<Option<System>> = const { RefCell::new(None) };
}

fn with_system<T>(act: impl FnOnce(&mut System) -> T) -> Option<T> {
    SYSTEM.with_borrow_mut(|system| system.as_mut().map(act))
}

fn with_build<T>(act: impl FnOnce(&mut Build, &mut Toolbox) -> T) -> Option<T> {
    BUILD.with_borrow_mut(|build| TOOLBOX.with_borrow_mut(|toolbox| build.as_mut().map(|build| act(build, toolbox))))
}

system_calls!(with_system);

#[unsafe(no_mangle)]
extern "C" fn give() {
    let [name, contents] = letters();
    TOOLBOX.with_borrow_mut(|toolbox| toolbox.give(&text(name), contents));
}

#[unsafe(no_mangle)]
extern "C" fn open() -> i32 {
    let [order] = letters();
    let build = Build::new(json(&order));
    let needs = reply_json(build.needs());
    BUILD.set(Some(build));
    needs
}

#[unsafe(no_mangle)]
extern "C" fn next() -> bool {
    let setup = with_build(|build, toolbox| build.next(toolbox)).flatten();
    SYSTEM.set(setup.map(|setup| System::new(Program, setup, Plumbing::default())));
    SYSTEM.with_borrow(Option::is_some)
}

#[unsafe(no_mangle)]
extern "C" fn ran() {
    let [thrown] = letters();
    let thrown = Some(text(thrown)).filter(|message| !message.is_empty());
    if let Some(mut system) = SYSTEM.take() {
        let (stopped, said) = (system.close(), text(system.stderr()));
        let end = End { files: system.into_files(), said, stopped, thrown };
        with_build(|build, toolbox| build.ran(toolbox, end));
    }
}

#[unsafe(no_mangle)]
extern "C" fn built() -> i32 {
    with_build(|build, _| reply_json(&build.built())).unwrap_or(NONE)
}

#[unsafe(no_mangle)]
extern "C" fn made() -> i32 {
    let made = with_build(|build, toolbox| build.made(toolbox)).flatten();
    BUILD.set(None);
    made.map_or(NONE, reply)
}
