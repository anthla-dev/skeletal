use std::iter::{once, zip};
use std::time::Duration;

use common::text::output;
use judge::{Checker, Comparison, DiffWindow, TrapKind, compare, window};
use locate::{Place, Sampler, Sampling, Span, Trace, crash};
use pipe::{Reader, Recorder, Shared, Side, Writer};
use rewrite::{Changes, EARLY_PAGES, FUEL, MOST_STACKS, OVERFLOW_FLAG, PAGE_BYTES, SAMPLER, UNMAPPED, copy};
use serde::{Deserialize, Serialize};
use system::{Files, Machine, Plumbing, Setup, System};

use crate::ending::{Ending, Full, Thrown, describe};

const MS_IN_A_SECOND: f64 = 1e3;

const LINKED: u32 = 0;
const STDIN: u32 = 1;
const STDOUT: u32 = 2;
const LOG: u32 = 3;

const PROGRAM: &str = "main";
const STDERR_KEPT: usize = 256 * 1024;

pub trait Host {
    type Machine: Machine;

    fn machine(&self) -> Self::Machine;
    fn memory_bytes(&self) -> f64;
    fn grow_memory(&self, pages: u32) -> bool;
    fn global(&self, name: &str) -> i32;
    fn set_global(&self, name: &str, value: i32);
    fn call_when_out_of_fuel(&self, table: &str);
    fn tell(&self, said: &Said, enclosed: &[&[u8]]);
}

#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub args: Vec<String>,
    pub file_names: Vec<String>,
    pub output_limit: usize,
    pub keep_stdout: usize,
    pub has_expected: bool,
    pub checker: Checker,
    pub eps: f64,
    pub side: Option<Side>,
    pub sources: Vec<String>,
    pub is_deep: bool,
    pub will_go_deeper: bool,
    pub sampling: Option<Sampling>,
}

#[derive(Debug, Clone, Default)]
pub struct Letters {
    pub files: Vec<Vec<u8>>,
    pub input: Vec<u8>,
    pub expected: String,
}

#[derive(Debug, Clone)]
struct Expected {
    text: String,
    checker: Checker,
    tolerance: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Printed {
    pub stdout_bytes: usize,
    pub check: Option<Comparison>,
    pub diff: Option<DiffWindow>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Report<'a> {
    #[serde(flatten)]
    pub ending: Ending,
    #[serde(flatten)]
    pub printed: Printed,
    pub wall_ms: f64,
    pub memory_bytes: f64,
    pub crash: Vec<Place<'a>>,
    pub hot: Vec<Span<'a>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Said<'a> {
    Started,
    Finished,
    Sampled { hot: Vec<Span<'a>> },
    Result(Report<'a>),
}

#[derive(Debug)]
pub struct Run<H: Host, S> {
    host: H,
    system: System<H::Machine, S>,
    expected: Option<Expected>,
    keep_stdout: usize,
    linked: S,
    sources: Vec<String>,
    changes: Changes,
    will_go_deeper: bool,
    sampling: Option<Sampling>,
    sampler: Option<Sampler>,
    grown_early: u32,
    stacks: u32,
    full_at: Option<Trace>,
    started_at: Option<f64>,
    wall_ms: f64,
}

impl<H: Host, S: Shared> Run<H, S> {
    pub fn open(host: H, memory: impl Fn(u32) -> S, job: Job, letters: Letters) -> Self {
        let mut files = Files::new(job.output_limit);
        for (name, contents) in zip(&job.file_names, letters.files) {
            files.put(name, contents);
        }
        let setup = Setup {
            args: once(PROGRAM.into()).chain(job.args).collect(),
            input: letters.input,
            files: (!job.file_names.is_empty()).then_some(files),
            output_limit: job.output_limit,
            keep_stdout: if job.has_expected { job.output_limit } else { job.keep_stdout },
            keep_stderr: STDERR_KEPT,
        };
        let expected = Expected { text: letters.expected, checker: job.checker, tolerance: job.eps };
        let plumbing = job.side.map_or_else(Plumbing::default, |side| Plumbing {
            stdin: Some(Reader::new(memory(STDIN))),
            stdout: Some(Writer::new(memory(STDOUT))),
            recorder: Some(Recorder::new(memory(LOG), side)),
        });
        Self {
            system: System::new(host.machine(), setup, plumbing),
            host,
            expected: job.has_expected.then_some(expected),
            keep_stdout: job.keep_stdout,
            linked: memory(LINKED),
            sources: job.sources,
            changes: Changes { is_sampled: job.sampling.is_some(), is_deep: job.is_deep },
            will_go_deeper: job.will_go_deeper,
            sampling: job.sampling,
            sampler: None,
            grown_early: 0,
            stacks: 0,
            full_at: None,
            started_at: None,
            wall_ms: 0.0,
        }
    }

    pub fn copy(&self) -> Vec<u8> {
        copy(&self.linked(), self.changes)
    }

    pub fn grow_early(&mut self) -> bool {
        if self.changes.is_deep && self.host.grow_memory(EARLY_PAGES) {
            self.grown_early = EARLY_PAGES * PAGE_BYTES;
        }
        self.changes.is_deep
    }

    pub fn begin(&mut self) {
        self.system.unmap(self.host.global(UNMAPPED).cast_unsigned());
        self.host.tell(&Said::Started, &[]);
        let now_ms = self.now_ms();
        self.started_at = Some(now_ms);
        if let Some(window) = self.sampling {
            let sampler = Sampler::start(window, now_ms);
            self.host.set_global(FUEL, sampler.fuel());
            self.host.call_when_out_of_fuel(SAMPLER);
            self.sampler = Some(sampler);
        }
    }

    pub fn system(&mut self) -> &mut System<H::Machine, S> {
        &mut self.system
    }

    pub fn open_stack(&mut self) -> bool {
        let has_room = self.stacks < MOST_STACKS;
        self.stacks += u32::from(has_room);
        has_room
    }

    pub fn close_stack(&mut self) {
        self.stacks = self.stacks.saturating_sub(1);
    }

    pub fn stop_too_deep(&mut self, at: Trace) {
        self.full_at = Some(at);
    }

    pub fn is_looking(&self) -> bool {
        self.sampler.as_ref().is_some_and(Sampler::is_looking)
    }

    pub fn look(&mut self, now_ms: f64, at: Option<Trace>) {
        let fuel_left = self.host.global(FUEL);
        let Some(sampler) = &mut self.sampler else { return };
        let is_over = sampler.note(now_ms, fuel_left, at);
        self.host.set_global(FUEL, sampler.fuel());
        if is_over {
            let linked = self.linked();
            self.host.tell(&Said::Sampled { hot: self.hot(&linked) }, &[]);
        }
        let now_ms = self.now_ms();
        if let Some(sampler) = &mut self.sampler {
            sampler.resume(now_ms);
        }
    }

    pub fn end(&mut self) {
        self.wall_ms = self.started_at.map_or(0.0, |started_at| (self.now_ms() - started_at).round());
        self.host.tell(&Said::Finished, &[]);
    }

    pub fn report(mut self, thrown: Option<&Thrown>) {
        let has_overflowed = self.host.global(OVERFLOW_FLAG) != 0;
        let full = self.full_at.as_ref().map(|_| Full::EveryStack).or(has_overflowed.then_some(Full::ItsStack));
        let ending = describe(self.system.close(), full, thrown);
        let printed = self.compare(&ending);
        let runs_again = |kind| self.will_go_deeper && kind == TrapKind::BrowserStack;
        let crashed_at = match &ending.trap {
            Some(trap) if !runs_again(trap.kind) => {
                self.full_at.take().or(thrown.map(|thrown| Trace::of(&thrown.stack)))
            }
            _ => None,
        };
        let linked = if crashed_at.is_some() || self.sampler.is_some() { self.linked() } else { Vec::new() };
        let report = Report {
            ending,
            printed,
            wall_ms: self.wall_ms,
            memory_bytes: self.memory_bytes(),
            crash: crashed_at.map_or_else(Vec::new, |at| crash(&linked, self.changes, &at, |name| self.is_ours(name))),
            hot: self.hot(&linked),
        };
        let stdout = self.system.stdout();
        let stdout = stdout.get(..self.keep_stdout).unwrap_or(stdout);
        self.host.tell(&Said::Result(report), &[stdout, &self.system.stderr()]);
    }

    fn compare(&self, ending: &Ending) -> Printed {
        let printed = |check, diff| Printed { stdout_bytes: self.system.stdout_bytes(), check, diff };
        let finished = ending.trap.is_none() && ending.exit == 0;
        let Some(expected) = self.expected.as_ref().filter(|_| finished) else { return printed(None, None) };
        let actual = output(self.system.stdout());
        let check = compare(expected.checker, expected.tolerance, &expected.text, &actual);
        let diff = (!check.ok).then(|| window(&expected.text, &actual, check.expected_line, check.actual_line));
        printed(Some(check), diff)
    }

    fn memory_bytes(&self) -> f64 {
        self.host.memory_bytes() + f64::from(self.system.unmapped()) - f64::from(self.grown_early)
    }

    fn now_ms(&self) -> f64 {
        Duration::from_nanos(self.host.machine().steady_clock_ns()).as_secs_f64() * MS_IN_A_SECOND
    }

    fn linked(&self) -> Vec<u8> {
        let mut linked = vec![0; self.linked.size() as usize];
        self.linked.read(0, &mut linked);
        linked
    }

    fn is_ours(&self, name: &str) -> bool {
        self.sources.iter().any(|source| source == name)
    }

    fn hot<'a>(&self, linked: &'a [u8]) -> Vec<Span<'a>> {
        let find = |sampler: &Sampler| sampler.hot(linked, self.changes, |name| self.is_ours(name));
        self.sampler.as_ref().map_or_else(Vec::new, find)
    }
}
