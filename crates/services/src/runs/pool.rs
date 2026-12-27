use std::cell::{Cell, RefCell};
use std::rc::Rc;

use browser::{
    Kind, Letter, Message, Module, Task, Worker, is_online, load_runner, now_ms, sleep, spawn, switches_stacks, unless,
    within,
};
use common::limits::WAITS_MS;
use judge::End;
use pipe::Observer;
use sandbox::Said;

use super::program::{Copy, Errand, Pipes, Program, Ran};

const LONGEST_START_MS: f64 = 30_000.0;
const LONGEST_CHECK_MS: f64 = 60_000.0;
const LONGEST_REST_MS: f64 = 1000.0;
const MOST_USE_MS: f64 = 20.0;
const WARM_MS: f64 = 100.0;
const SETTLE_MS: f64 = 150.0;
const QUICK_MS: f64 = 10.0;

const NOT_STARTED: &str = "the program did not start within 30 s";
const NOT_COMPARED: &str = "comparing the output took longer than 60 s";
const NOT_LOADED: &str = "couldn’t load the runner. Check your connection, then try again.";
const CRASHED: &str = "the runner worker crashed";

#[derive(Debug)]
struct Runner {
    worker: Worker,
    used_ms: f64,
}

impl Runner {
    fn start(module: Module) -> Self {
        let worker = Worker::start(Kind::Run);
        worker.post(module.into());
        Self { worker, used_ms: 0.0 }
    }
}

#[derive(Debug, Default)]
struct Pool {
    resting: RefCell<Vec<Runner>>,
    refreshes: RefCell<Option<Task>>,
    running: Cell<u32>,
    ended: Cell<u32>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Runs(Rc<Pool>);

impl Runs {
    async fn prepare_now(&self) {
        let Some(module) = load_runner().await else { return };
        let mut resting = self.0.resting.borrow_mut();
        if resting.is_empty() && self.0.running.get() == 0 {
            resting.push(Runner::start(module));
        }
    }

    pub(crate) fn prepare(&self) {
        let runs = self.clone();
        spawn(async move { runs.prepare_now().await });
    }

    async fn take(&self) -> Option<Runner> {
        self.0.refreshes.take();
        loop {
            let resting = self.0.resting.borrow_mut().pop();
            match resting {
                Some(runner) if !runner.worker.is_silent() => {}
                Some(runner) => return Some(runner),
                None => return Some(Runner::start(load_runner().await?)),
            }
        }
    }

    fn give_back(&self, runner: Runner, ran_ms: f64) {
        let used_ms = runner.used_ms + ran_ms;
        if used_ms > MOST_USE_MS {
            return;
        }
        self.0.resting.borrow_mut().push(Runner { used_ms, ..runner });
        let runs = self.clone();
        let refresh = async move {
            sleep(LONGEST_REST_MS).await;
            runs.0.resting.take();
            runs.prepare_now().await;
        };
        self.0.refreshes.replace(Some(Task::start(refresh)));
    }

    pub(super) async fn once(
        &self,
        program: &Program,
        copy: &Copy,
        errand: &Errand,
        pipes: Option<&Pipes>,
        kill_after_ms: f64,
    ) -> Ran {
        let running = Running::new(self, pipes);
        let ends = running.run(|| errand.order(program, copy, pipes), copy, kill_after_ms);
        let ended = match pipes {
            Some(pipes) => unless(pipes.are_stuck.after(0), ends).await.unwrap_or(Err(End::Stuck)),
            None => ends.await,
        };
        running.finish(ended)
    }

    async fn once_warm(&self, program: &Program, copy: &Copy, errand: &Errand, kill_after_ms: f64) -> Ran {
        let longest_ms = copy.longest_ms.get();
        if longest_ms < WARM_MS {
            let ran = self.once(program, copy, errand, None, WARM_MS).await;
            let is_warm_enough = ran.run.wall_ms < QUICK_MS.max(2.0 * longest_ms);
            copy.longest_ms.set(longest_ms.max(ran.run.wall_ms));
            match ran.run.end {
                End::TimedOut => {}
                End::Failed(_) => return ran,
                _ if is_warm_enough || ran.has_overflowed() => return ran,
                _ => {}
            }
            sleep(SETTLE_MS).await;
        }
        self.once(program, copy, errand, None, kill_after_ms).await
    }

    pub(crate) async fn run(&self, program: &Program, errand: &Errand, kill_after_ms: f64) -> Ran {
        let ran = self.once(program, &program.plain, errand, None, kill_after_ms).await;
        if !ran.has_overflowed() || !switches_stacks() {
            return ran;
        }
        self.once(program, &program.deep, errand, None, kill_after_ms).await
    }

    pub(crate) async fn measure(&self, program: &Program, errand: &Errand, kill_after_ms: f64) -> Ran {
        let ran = self.once_warm(program, &program.plain, errand, kill_after_ms).await;
        if !ran.has_overflowed() || !switches_stacks() {
            return ran;
        }
        self.once_warm(program, &program.deep, errand, kill_after_ms).await
    }
}

struct Heard {
    said: Said<String>,
    printed: Vec<Letter>,
}

async fn hear(worker: &Worker, copy: &Copy) -> Result<Heard, String> {
    loop {
        let message = match worker.hear().await {
            browser::Heard::Said(message) => message,
            browser::Heard::Failed(why) => return Err(why),
        };
        if let Some(module) = message.module {
            copy.module.replace(Some(module));
            continue;
        }
        let said = serde_json::from_str(&message.text).map_err(|error| error.to_string())?;
        return Ok(Heard { said, printed: message.letters });
    }
}

fn crashed(why: String) -> End {
    End::Failed(if why.is_empty() { CRASHED.into() } else { why })
}

struct Running<'a> {
    runs: &'a Runs,
    pipes: Option<&'a Pipes>,
    started_at: Cell<Option<f64>>,
    ended_at: Cell<Option<u32>>,
}

impl<'a> Running<'a> {
    fn new(runs: &'a Runs, pipes: Option<&'a Pipes>) -> Self {
        runs.0.running.update(|running| running + 1);
        Self { runs, pipes, started_at: Cell::default(), ended_at: Cell::default() }
    }

    async fn start(&self, order: impl Fn() -> Message, copy: &Copy) -> Result<(Runner, Heard), End> {
        let mut waits = WAITS_MS.into_iter();
        loop {
            let runner = self.runs.take().await.ok_or_else(|| End::Failed(NOT_LOADED.into()))?;
            runner.worker.post(order());
            let why = match hear(&runner.worker, copy).await {
                Ok(heard) => return Ok((runner, heard)),
                Err(why) => why,
            };
            match waits.next().filter(|_| why.is_empty() && is_online()) {
                Some(ms) => sleep(ms.into()).await,
                None => return Err(crashed(why)),
            }
        }
    }

    async fn run(&self, order: impl Fn() -> Message, copy: &Copy, kill_after_ms: f64) -> Result<(Runner, Heard), End> {
        let started = within(LONGEST_START_MS, self.start(order, copy)).await;
        let (runner, mut heard) = started.unwrap_or_else(|| Err(End::Failed(NOT_STARTED.into())))?;
        if heard.said == Said::Started {
            self.started_at.set(Some(now_ms()));
            let finishes = within(kill_after_ms, hear(&runner.worker, copy)).await;
            heard = finishes.ok_or(End::TimedOut)?.map_err(crashed)?;
        }
        if heard.said == Said::Finished {
            self.end();
            let reports = within(LONGEST_CHECK_MS, hear(&runner.worker, copy)).await;
            heard = reports.ok_or_else(|| End::Failed(NOT_COMPARED.into()))?.map_err(crashed)?;
        }
        Ok((runner, heard))
    }

    fn end(&self) -> u32 {
        self.ended_at.get().unwrap_or_else(|| {
            let pool = &self.runs.0;
            pool.running.update(|running| running - 1);
            pool.ended.update(|ended| ended + 1);
            self.ended_at.set(Some(pool.ended.get()));
            pool.ended.get()
        })
    }

    fn finish(&self, ended: Result<(Runner, Heard), End>) -> Ran {
        let mut ran = match ended {
            Ok((runner, Heard { said: Said::Report(report), printed })) => {
                if report.end.trap().is_none() {
                    self.runs.give_back(runner, report.wall_ms);
                }
                Ran::reported(report, printed)
            }
            Ok((_, Heard { said: Said::Sampled(hot), .. })) => Ran::only(End::Exited(0), 0.0, hot),
            Ok(_) => Ran::only(crashed(String::new()), 0.0, Vec::new()),
            Err(end) => {
                let is_cut = matches!(end, End::TimedOut | End::Stuck);
                let started_at = self.started_at.get().filter(|_| is_cut);
                Ran::only(end, started_at.map_or(0.0, |at| (now_ms() - at).round()), Vec::new())
            }
        };
        ran.run.ended_at = self.end();
        ran
    }
}

impl Drop for Running<'_> {
    fn drop(&mut self) {
        if let Some(pipes) = self.pipes {
            Observer::new(&pipes.stdout).close_writer();
            Observer::new(&pipes.stdin).close_reader();
        }
        self.end();
        self.runs.prepare();
    }
}
