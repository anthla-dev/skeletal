use std::num::NonZero;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread;

use crate::files::Result;

pub(crate) type Job<'a> = Box<dyn FnOnce() -> Result<()> + Send + 'a>;

#[derive(Debug)]
pub(crate) struct Once<T>(OnceLock<std::result::Result<T, String>>);

impl<T> Default for Once<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Once<T> {
    pub(crate) const fn new() -> Self {
        Self(OnceLock::new())
    }

    pub(crate) fn get(&self, make: impl FnOnce() -> Result<T>) -> Result<&T> {
        let done = self.0.get_or_init(|| make().map_err(|problem| problem.to_string()));
        done.as_ref().map_err(|problem| problem.as_str().into())
    }
}

pub(crate) fn lock<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn run(jobs: Vec<Job<'_>>) -> Result<()> {
    let at_once = thread::available_parallelism().map_or(1, NonZero::get).min(jobs.len());
    let waiting = Mutex::new(jobs.into_iter());
    let failed = Mutex::new(None);
    let next = || if lock(&failed).is_some() { None } else { lock(&waiting).next() };
    thread::scope(|scope| {
        for _ in 0..at_once {
            scope.spawn(|| {
                while let Some(job) = next() {
                    if let Err(problem) = job() {
                        lock(&failed).get_or_insert(problem);
                    }
                }
            });
        }
    });
    lock(&failed).take().map_or(Ok(()), Err)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    fn counting(done: &AtomicU32, fails: impl Fn(u32) -> bool) -> Vec<Job<'_>> {
        let job = |number: u32| {
            let fails = fails(number);
            Box::new(move || {
                done.fetch_add(1, Ordering::Relaxed);
                if fails { Err(format!("job {number} failed").into()) } else { Ok(()) }
            }) as Job<'_>
        };
        (0..100).map(job).collect()
    }

    #[test]
    fn every_job_runs() {
        let done = AtomicU32::new(0);
        run(counting(&done, |_| false)).unwrap();
        assert_eq!(done.load(Ordering::Relaxed), 100);
        run(Vec::new()).unwrap();
    }

    #[test]
    fn no_job_starts_after_one_has_failed() {
        let done = AtomicU32::new(0);
        let problem = run(counting(&done, |_| true)).unwrap_err();
        assert!(problem.to_string().ends_with("failed"));
        assert!(done.load(Ordering::Relaxed) < 100);
    }
}
