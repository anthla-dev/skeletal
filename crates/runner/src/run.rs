use std::cell::RefCell;

use door::{SharedMemory, json, letters, reply, text, texts};
use locate::Trace;
use sandbox::{Contents, Errno, Halt, Job, Sandbox, Thrown};

use crate::script::{Script, put_trace, steady_clock_ms};

type Run = sandbox::Run<Script, SharedMemory>;

thread_local! {
    static RUN: RefCell<Option<Run>> = const { RefCell::new(None) };
}

fn with<T>(act: impl FnOnce(&mut Run) -> T) -> Option<T> {
    RUN.with_borrow_mut(|run| run.as_mut().map(act))
}

fn stop_here() -> ! {
    std::arch::wasm32::unreachable()
}

pub(crate) fn call(act: impl FnOnce(&mut Sandbox<Script, SharedMemory>) -> Result<(), Halt>) -> u32 {
    match with(|run| act(run.system())) {
        Some(Ok(())) => Errno::Success as u32,
        Some(Err(Halt::Refused(error))) => error as u32,
        Some(Err(Halt::Stopped)) => stop_here(),
        None => Errno::NotSupported as u32,
    }
}

pub(crate) fn exit(code: i32) -> ! {
    with(|run| run.system().proc_exit(code));
    stop_here()
}

#[unsafe(no_mangle)]
extern "C" fn open() {
    let [job, input, expected] = letters();
    let job: Job = json(&job);
    let mut files: Vec<_> = job.file_names.iter().flat_map(|_| letters::<1>()).collect();
    files.reverse();
    RUN.set(Some(Run::open(Script, SharedMemory, job, Contents { files, input, expected: text(expected) })));
}

#[unsafe(no_mangle)]
extern "C" fn copy() -> i32 {
    reply(with(|run| run.copy()).unwrap_or_default())
}

#[unsafe(export_name = "growEarly")]
extern "C" fn grow_early() -> bool {
    with(Run::grow_early).unwrap_or(false)
}

#[unsafe(no_mangle)]
extern "C" fn begin() {
    with(Run::begin);
}

#[unsafe(export_name = "openStack")]
extern "C" fn open_stack() {
    if with(Run::open_stack) == Some(true) {
        return;
    }
    put_trace();
    let [stack] = texts();
    with(|run| run.stop_too_deep(Trace::below_the_engine(&stack)));
    stop_here()
}

#[unsafe(export_name = "closeStack")]
extern "C" fn close_stack() {
    with(Run::close_stack);
}

#[unsafe(export_name = "outOfFuel")]
extern "C" fn out_of_fuel() {
    let now = steady_clock_ms();
    let mut at = None;
    if with(|run| run.is_looking()) == Some(true) {
        put_trace();
        let [stack] = texts();
        at = Some(Trace::below_the_engine(&stack));
    }
    with(|run| run.look(now, at));
}

#[unsafe(no_mangle)]
extern "C" fn end() {
    with(Run::end);
}

#[unsafe(no_mangle)]
extern "C" fn report(has_thrown: bool) {
    let thrown = has_thrown.then(|| {
        let [thrown] = letters();
        json::<Thrown>(&thrown)
    });
    if let Some(run) = RUN.take() {
        run.report(thrown.as_ref());
    }
}
