use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll, Wake, Waker};

use futures_executor::{LocalPool, LocalSpawner};
use futures_util::task::LocalSpawnExt;

#[derive(Debug)]
struct Timer {
    until_ms: f64,
    sleeper: Option<Waker>,
}

#[derive(Debug, Default)]
struct Clock {
    now_ms: Cell<f64>,
    timers: RefCell<BTreeMap<u64, Timer>>,
    made: Cell<u64>,
}

impl Clock {
    fn ring_next(&self, latest_ms: f64) -> bool {
        let next = self.timers.borrow().values().map(|timer| timer.until_ms).min_by(f64::total_cmp);
        let Some(until_ms) = next.filter(|&until_ms| until_ms <= latest_ms) else { return false };
        self.now_ms.set(self.now_ms.get().max(until_ms));
        let rung: Vec<_> = self.timers.borrow_mut().extract_if(.., |_, timer| timer.until_ms <= until_ms).collect();
        for sleeper in rung.into_iter().filter_map(|(_, timer)| timer.sleeper) {
            sleeper.wake();
        }
        true
    }
}

thread_local! {
    static POOL: RefCell<LocalPool> = RefCell::new(LocalPool::new());
    static SPAWNER: LocalSpawner = POOL.with_borrow(LocalPool::spawner);
    static CLOCK: Clock = Clock::default();
}

pub fn now_ms() -> f64 {
    CLOCK.with(|clock| clock.now_ms.get())
}

pub fn spawn(work: impl Future<Output = ()> + 'static) {
    let _ = SPAWNER.try_with(|spawner| spawner.spawn_local(work));
}

#[derive(Debug)]
pub struct Sleep {
    timer: u64,
    until_ms: f64,
}

pub fn sleep(ms: f64) -> Sleep {
    CLOCK.with(|clock| {
        let (timer, until_ms) = (clock.made.get(), clock.now_ms.get() + ms.max(0.0));
        clock.made.set(timer + 1);
        clock.timers.borrow_mut().insert(timer, Timer { until_ms, sleeper: None });
        Sleep { timer, until_ms }
    })
}

impl Future for Sleep {
    type Output = ();

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if now_ms() >= self.until_ms {
            return Poll::Ready(());
        }
        CLOCK.with(|clock| {
            if let Some(timer) = clock.timers.borrow_mut().get_mut(&self.timer) {
                timer.sleeper = Some(context.waker().clone());
            }
        });
        Poll::Pending
    }
}

impl Drop for Sleep {
    fn drop(&mut self) {
        let _ = CLOCK.try_with(|clock| clock.timers.borrow_mut().remove(&self.timer));
    }
}

pub fn settle() {
    POOL.with_borrow_mut(LocalPool::run_until_stalled);
}

pub fn advance(ms: f64) {
    let end = now_ms() + ms;
    settle();
    while CLOCK.with(|clock| clock.ring_next(end)) {
        settle();
    }
    CLOCK.with(|clock| clock.now_ms.set(end));
    settle();
}

struct Flag(AtomicBool);

impl Wake for Flag {
    fn wake(self: Arc<Self>) {
        self.0.store(true, Ordering::Relaxed);
    }
}

pub fn finish<T>(work: impl Future<Output = T>) -> T {
    let mut work = pin!(work);
    let is_woken = Arc::new(Flag(AtomicBool::new(true)));
    let waker = Waker::from(Arc::clone(&is_woken));
    loop {
        if is_woken.0.swap(false, Ordering::Relaxed)
            && let Poll::Ready(done) = work.as_mut().poll(&mut Context::from_waker(&waker))
        {
            return done;
        }
        settle();
        let can_go_on = is_woken.0.load(Ordering::Relaxed) || CLOCK.with(|clock| clock.ring_next(f64::INFINITY));
        assert!(can_go_on, "nothing is left that could go on");
    }
}
