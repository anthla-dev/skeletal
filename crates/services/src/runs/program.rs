use std::cell::{Cell, RefCell};
use std::rc::Rc;

use browser::{Bytes, Letter, Memory, Message, Module, News, Text, switches_stacks};
use common::limits::{KB, LIMITS};
use judge::{Checker, DiffWindow, End};
use locate::{Place, Sampling, Span};
use pipe::Side;
use sandbox::{Job, Report};

use crate::to_json;

pub(crate) const READ_STDOUT: u32 = 256 * KB;

#[derive(Debug)]
pub(super) struct Copy {
    pub(super) is_deep: bool,
    pub(super) module: RefCell<Option<Module>>,
    pub(super) longest_ms: Cell<f64>,
}

impl Copy {
    fn new(is_deep: bool) -> Self {
        Self { is_deep, module: RefCell::default(), longest_ms: Cell::default() }
    }
}

#[derive(Debug)]
pub(crate) struct Program {
    linked: Memory,
    sampling: Option<Sampling>,
    pub(super) plain: Copy,
    pub(super) deep: Copy,
}

impl Program {
    pub(crate) fn new(linked: Memory) -> Self {
        Self { linked, sampling: None, plain: Copy::new(false), deep: Copy::new(true) }
    }

    pub(crate) fn sampled(&self, sampling: Sampling) -> Self {
        Self { sampling: Some(sampling), ..Self::new(self.linked.clone()) }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Errand {
    pub(crate) files: Vec<(&'static str, Letter)>,
    pub(crate) input: Letter,
    pub(crate) expected: Option<Letter>,
    pub(crate) keep_stdout: u32,
    pub(crate) checker: Checker,
    pub(crate) eps: f64,
    pub(crate) sources: Vec<String>,
}

#[derive(Debug, Clone)]
pub(super) struct Pipes {
    pub(super) stdin: Memory,
    pub(super) stdout: Memory,
    pub(super) log: Memory,
    pub(super) side: Side,
    pub(super) are_stuck: Rc<News>,
}

impl Errand {
    pub(super) fn order(&self, program: &Program, copy: &Copy, pipes: Option<&Pipes>) -> Message {
        let names: Vec<String> = self.files.iter().map(|(name, _)| (*name).into()).collect();
        let job = Job {
            args: names.clone(),
            file_names: names,
            output_limit: LIMITS.output_bytes as usize,
            keep_stdout: self.keep_stdout as usize,
            has_expected: self.expected.is_some(),
            checker: self.checker,
            eps: self.eps,
            side: pipes.map(|pipes| pipes.side),
            sources: self.sources.clone(),
            is_deep: copy.is_deep,
            will_go_deeper: !copy.is_deep && switches_stacks(),
            sampling: program.sampling,
        };
        let plumbing = pipes.into_iter().flat_map(|Pipes { stdin, stdout, log, .. }| [stdin, stdout, log]);
        let files = self.files.iter().map(|(_, contents)| contents);
        let expected = self.expected.clone().unwrap_or_else(|| Letter::Text(Text::from("")));
        Message {
            text: to_json(&job),
            module: copy.module.borrow().clone(),
            memories: [&program.linked].into_iter().chain(plumbing).cloned().collect(),
            letters: files.chain([&self.input, &expected]).cloned().collect(),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Ran {
    pub(crate) run: judge::Run,
    pub(crate) stdout: Bytes,
    pub(crate) diff: Option<DiffWindow>,
    pub(crate) crash: Vec<Place<String>>,
    pub(crate) hot: Vec<Span<String>>,
}

impl Ran {
    pub(super) fn only(end: End, wall_ms: f64, hot: Vec<Span<String>>) -> Self {
        let run = judge::Run {
            end,
            wall_ms,
            memory_bytes: 0.0,
            ended_at: 0,
            check: None,
            stdout_bytes: 0,
            stdout: Vec::new(),
            stderr: Vec::new(),
        };
        Self { run, stdout: Bytes::default(), diff: None, crash: Vec::new(), hot }
    }

    pub(super) fn reported(report: Report<String>, printed: Vec<Letter>) -> Self {
        let Report { end, stdout_bytes, check, diff, wall_ms, memory_bytes, crash, hot } = report;
        let mut printed = printed.into_iter().map(|letter| match letter {
            Letter::Bytes(bytes) => bytes,
            Letter::Text(_) => Bytes::default(),
        });
        let (stdout, stderr) = (printed.next().unwrap_or_default(), printed.next().unwrap_or_default());
        let run = judge::Run {
            end,
            wall_ms,
            memory_bytes,
            ended_at: 0,
            check,
            stdout_bytes,
            stdout: stdout.first(READ_STDOUT),
            stderr: stderr.first(u32::MAX),
        };
        Self { run, stdout, diff, crash, hot }
    }

    pub(super) fn has_overflowed(&self) -> bool {
        self.run.end.trap() == Some(judge::TrapKind::BrowserStack)
    }
}
