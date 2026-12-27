#![forbid(unsafe_code)]

mod abi;
mod calls;
mod files;
mod streams;

pub use abi::Errno;
pub use calls::Halt;
pub use files::{Contents, Files};

use pipe::{Reader, Recorder, Shared, Writer};

use files::Node;
use streams::{LastBytes, Output, Scratch};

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

#[derive(Debug, Clone, Default)]
pub struct Setup {
    pub args: Vec<String>,
    pub input: Vec<u8>,
    pub files: Option<Files>,
    pub output_limit: usize,
    pub keep_stdout: usize,
    pub keep_stderr: usize,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    Exit(i32),
    OutputLimit,
    Raised(u32),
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
pub struct System<M, S> {
    guest: Guest<M>,
    args: Vec<String>,
    table: Vec<Option<Descriptor<S>>>,
    files: Files,
    output: Output,
    errors: LastBytes,
    recorder: Option<Recorder<S>>,
    scratch: Scratch,
    stopped: Option<Stop>,
}

impl<M: Machine, S: Shared> System<M, S> {
    pub fn new(machine: M, setup: Setup, plumbing: Plumbing<S>) -> Self {
        let Setup { args, input, files, output_limit, keep_stdout, keep_stderr } = setup;
        let folder = files.is_some().then_some(Descriptor::Directory { node: Files::ROOT, preopened: true });
        let mut files = files.unwrap_or_else(|| Files::new(output_limit));
        let stdin = plumbing.stdin.map_or_else(
            || {
                let node = files.unnamed(input.into());
                Descriptor::File { node, at: 0, readable: true, writable: false, append: false }
            },
            Descriptor::PipeIn,
        );
        let stdout = plumbing.stdout.map_or(Descriptor::Output, Descriptor::PipeOut);
        Self {
            guest: Guest { machine, unmapped: 0 },
            args,
            table: vec![Some(stdin), Some(stdout), Some(Descriptor::Errors), folder],
            files,
            output: Output::new(output_limit, keep_stdout),
            errors: LastBytes::new(keep_stderr),
            recorder: plumbing.recorder,
            scratch: Scratch::default(),
            stopped: None,
        }
    }

    pub fn unmap(&mut self, first_bytes: u32) {
        self.guest.unmapped = first_bytes;
    }

    pub fn unmapped(&self) -> u32 {
        self.guest.unmapped
    }

    fn stop(&mut self, why: Stop) -> Halt {
        self.stopped.get_or_insert(why);
        Halt::Stopped
    }

    pub fn close(&mut self) -> Option<Stop> {
        self.table.drain(..).flatten().for_each(close);
        self.stopped
    }

    pub fn stdout(&self) -> &[u8] {
        self.output.kept()
    }

    pub fn stdout_bytes(&self) -> usize {
        self.output.total()
    }

    pub fn stderr(&self) -> Vec<u8> {
        self.errors.read()
    }

    pub fn into_files(self) -> Files {
        self.files
    }
}

fn close<S: Shared>(descriptor: Descriptor<S>) {
    match descriptor {
        Descriptor::PipeIn(reader) => reader.close(),
        Descriptor::PipeOut(writer) => writer.close(),
        Descriptor::File { .. } | Descriptor::Directory { .. } | Descriptor::Output | Descriptor::Errors => {}
    }
}
