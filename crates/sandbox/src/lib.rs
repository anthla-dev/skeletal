#![forbid(unsafe_code)]

mod abi;
mod ending;
mod files;
mod run;
mod streams;
mod system;

pub use abi::Errno;
pub use ending::{Stop, Thrown};
pub use run::{Contents, Host, Job, Report, Run, Said};
pub use system::Halt;

use common::text::output;
use judge::{Checker, Comparison, DiffWindow, Trap, compare, window};
use pipe::{Reader, Recorder, Shared, Writer};
use serde::Serialize;

use files::{Files, Node};
use streams::{LastBytes, Output, Scratch};

const STDERR_KEPT: usize = 256 * 1024;

pub trait Machine {
    fn read_guest(&self, at: u32, into: &mut [u8]) -> bool;
    fn write_guest(&self, at: u32, from: &[u8]) -> bool;
    fn wall_clock_ns(&self) -> u64;
    fn steady_clock_ns(&self) -> u64;
    fn fill_random(&self, into: &mut [u8]);
    fn sleep_ns(&self, ns: u64);
}

#[derive(Debug)]
struct Guest<M> {
    machine: M,
    unmapped: u32,
}

impl<M: Machine> Guest<M> {
    fn read(&self, at: u32, into: &mut [u8]) -> bool {
        into.is_empty() || at.checked_sub(self.unmapped).is_some_and(|at| self.machine.read_guest(at, into))
    }

    fn write(&self, at: u32, from: &[u8]) -> bool {
        from.is_empty() || at.checked_sub(self.unmapped).is_some_and(|at| self.machine.write_guest(at, from))
    }
}

#[derive(Debug, Clone)]
pub struct Setup {
    pub args: Vec<String>,
    pub input: Vec<u8>,
    pub files: Vec<(String, Vec<u8>)>,
    pub output_limit: usize,
    pub keep_stdout: usize,
    pub expected: Option<String>,
    pub checker: Checker,
    pub tolerance: f64,
}

#[derive(Debug)]
pub struct Plumbing<S> {
    pub stdin: Option<Reader<S>>,
    pub stdout: Option<Writer<S>>,
    pub recorder: Option<Recorder<S>>,
}

impl<S> Default for Plumbing<S> {
    fn default() -> Self {
        Self { stdin: None, stdout: None, recorder: None }
    }
}

#[derive(Debug)]
enum Descriptor<S> {
    File { node: Node, at: u64, readable: bool, writable: bool, append: bool },
    Directory { node: Node, preopened: bool },
    Output,
    Errors,
    PipeIn(Reader<S>),
    PipeOut(Writer<S>),
}

#[derive(Debug)]
pub struct Sandbox<M, S> {
    guest: Guest<M>,
    args: Vec<String>,
    table: Vec<Option<Descriptor<S>>>,
    files: Files,
    output: Output,
    errors: LastBytes,
    recorder: Option<Recorder<S>>,
    scratch: Scratch,
    stopped: Option<Stop>,
    expected: Option<String>,
    checker: Checker,
    tolerance: f64,
    keep_stdout: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct Ending {
    pub exit: i32,
    pub trap: Option<Trap>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Printed {
    pub stdout_bytes: usize,
    pub check: Option<Comparison>,
    pub diff: Option<DiffWindow>,
}

impl<M: Machine, S: Shared> Sandbox<M, S> {
    pub fn new(machine: M, setup: Setup, plumbing: Plumbing<S>) -> Self {
        let Setup { args, input, files, output_limit, keep_stdout, expected, checker, tolerance } = setup;
        let has_files = !files.is_empty();
        let mut files = Files::new(files, output_limit);
        let stdin = plumbing.stdin.map_or_else(
            || {
                let node = files.unnamed(input);
                Descriptor::File { node, at: 0, readable: true, writable: false, append: false }
            },
            Descriptor::PipeIn,
        );
        let stdout = plumbing.stdout.map_or(Descriptor::Output, Descriptor::PipeOut);
        let mut table = vec![Some(stdin), Some(stdout), Some(Descriptor::Errors)];
        if has_files {
            table.push(Some(Descriptor::Directory { node: Files::ROOT, preopened: true }));
        }
        let kept = if expected.is_some() { output_limit } else { keep_stdout };
        Self {
            guest: Guest { machine, unmapped: 0 },
            args: std::iter::once("main".into()).chain(args).collect(),
            table,
            files,
            output: Output::new(output_limit, kept),
            errors: LastBytes::new(STDERR_KEPT),
            recorder: plumbing.recorder,
            scratch: Scratch::default(),
            stopped: None,
            expected,
            checker,
            tolerance,
            keep_stdout,
        }
    }

    pub fn stop(&mut self, why: Stop) {
        self.stopped.get_or_insert(why);
    }

    pub fn end(&mut self, thrown: Option<&Thrown>) -> Ending {
        for descriptor in self.table.drain(..).flatten() {
            close(descriptor);
        }
        ending::describe(self.stopped, thrown)
    }

    pub fn compare(&self, ending: &Ending) -> Printed {
        let printed = |check, diff| Printed { stdout_bytes: self.output.total(), check, diff };
        let finished = ending.trap.is_none() && ending.exit == 0;
        let Some(expected) = self.expected.as_deref().filter(|_| finished) else { return printed(None, None) };
        let actual = output(self.output.kept());
        let check = compare(self.checker, self.tolerance, expected, &actual);
        let diff = (!check.ok).then(|| window(expected, &actual, check.expected_line, check.actual_line));
        printed(Some(check), diff)
    }

    pub fn stdout(&self) -> &[u8] {
        let kept = self.output.kept();
        kept.get(..self.keep_stdout).unwrap_or(kept)
    }

    pub fn stderr(&self) -> Vec<u8> {
        self.errors.read()
    }
}

fn close<S: Shared>(descriptor: Descriptor<S>) {
    match descriptor {
        Descriptor::PipeIn(reader) => reader.close(),
        Descriptor::PipeOut(writer) => writer.close(),
        Descriptor::File { .. } | Descriptor::Directory { .. } | Descriptor::Output | Descriptor::Errors => {}
    }
}
