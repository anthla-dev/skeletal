use std::cell::RefCell;

use pipe::{Reader, Recorder, Writer};
use sandbox::{Ending, Errno, Halt, Job, Plumbing, Sandbox, Setup, Stop, Thrown};

use crate::door::{NONE, json, letters, reply, reply_json, text};
use crate::page::{Program, SharedMemory, note_sample};

type System = Sandbox<Program, SharedMemory>;

thread_local! {
    static SYSTEM: RefCell<Option<System>> = const { RefCell::new(None) };
    static ENDING: RefCell<Option<Ending>> = const { RefCell::new(None) };
}

#[unsafe(export_name = "openProgram")]
extern "C" fn open_program() {
    let [job, input, expected] = letters();
    let job: Job = json(&job);
    let mut files: Vec<_> = job.file_names.into_iter().rev().map(|name| (name, take_file())).collect();
    files.reverse();
    let setup = Setup {
        args: job.args,
        input,
        files,
        output_limit: job.output_limit,
        keep_stdout: job.keep_stdout,
        expected: job.has_expected.then(|| text(expected)),
        checker: job.checker,
        tolerance: job.eps,
    };
    let plumbing = Plumbing {
        stdin: job.stdin.map(|pipe| Reader::new(SharedMemory(pipe))),
        stdout: job.stdout.map(|pipe| Writer::new(SharedMemory(pipe))),
        recorder: job.log.map(|(log, side)| Recorder::new(SharedMemory(log), side)),
    };
    SYSTEM.set(Some(Sandbox::new(Program, setup, plumbing)));
}

fn take_file() -> Vec<u8> {
    let [contents] = letters();
    contents
}

fn with<T>(act: impl FnOnce(&mut System) -> T) -> Option<T> {
    SYSTEM.with_borrow_mut(|system| system.as_mut().map(act))
}

pub(crate) fn call(act: impl FnOnce(&mut System) -> Result<(), Halt>) -> u32 {
    match with(act) {
        Some(Ok(())) => Errno::Success as u32,
        Some(Err(Halt::Refused(error))) => error as u32,
        Some(Err(Halt::Stopped)) => stop_here(),
        None => Errno::NotSupported as u32,
    }
}

pub(crate) fn stop_here() -> ! {
    std::arch::wasm32::unreachable()
}

pub(crate) fn exit(code: i32) -> ! {
    with(|system| system.proc_exit(code));
    stop_here()
}

#[unsafe(export_name = "stopTooDeep")]
extern "C" fn stop_too_deep() -> ! {
    with(|system| system.stop(Stop::TooDeep));
    stop_here()
}

#[unsafe(export_name = "sampleNow")]
extern "C" fn sample_now() {
    note_sample();
}

#[unsafe(export_name = "endProgram")]
extern "C" fn end_program(has_thrown: bool) -> i32 {
    let thrown = has_thrown.then(|| {
        let [thrown] = letters();
        json::<Thrown>(&thrown)
    });
    let ending = with(|system| system.end(thrown.as_ref()));
    let length = ending.as_ref().map_or(NONE, reply_json);
    ENDING.set(ending);
    length
}

#[unsafe(export_name = "comparePrinted")]
extern "C" fn compare_printed() -> i32 {
    ENDING.with_borrow(|ending| {
        let Some(ending) = ending else { return NONE };
        with(|system| system.compare(ending)).map_or(NONE, |printed| reply_json(&printed))
    })
}

#[unsafe(export_name = "programStdout")]
extern "C" fn program_stdout() -> i32 {
    with(|system| reply(system.stdout())).unwrap_or(NONE)
}

#[unsafe(export_name = "programStderr")]
extern "C" fn program_stderr() -> i32 {
    with(|system| reply(system.stderr())).unwrap_or(NONE)
}
