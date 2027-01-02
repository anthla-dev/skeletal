use std::cell::{Cell, RefCell};
use std::convert::Infallible;
use std::fmt::{self, Debug, Formatter};
use std::future::poll_fn;
use std::pin::{Pin, pin};
use std::rc::Rc;
use std::task::{Context, Poll};

use futures_util::future::{Either, select};

use crate::{sleep, spawn};

type Work = Pin<Box<dyn Future<Output = ()>>>;

struct Slot {
    work: RefCell<Option<Work>>,
    is_stopped: Cell<bool>,
}

impl Slot {
    fn go_on(&self, context: &mut Context<'_>) -> Poll<()> {
        let Some(mut work) = self.work.take() else { return Poll::Ready(()) };
        let progress = work.as_mut().poll(context);
        if progress.is_ready() || self.is_stopped.get() {
            return Poll::Ready(());
        }
        self.work.replace(Some(work));
        Poll::Pending
    }
}

#[must_use = "a task stops as soon as it is dropped"]
pub struct Task(Rc<Slot>);

impl Task {
    pub fn start(work: impl Future<Output = ()> + 'static) -> Self {
        let slot = Rc::new(Slot { work: RefCell::new(Some(Box::pin(work))), is_stopped: Cell::new(false) });
        let driven = Rc::clone(&slot);
        spawn(poll_fn(move |context| driven.go_on(context)));
        Self(slot)
    }
}

impl Drop for Task {
    fn drop(&mut self) {
        self.0.is_stopped.set(true);
        drop(self.0.work.take());
    }
}

impl Debug for Task {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(if self.0.work.borrow().is_some() { "Task(going on)" } else { "Task(over)" })
    }
}

pub async fn unless<T>(stopped: impl Future<Output = ()>, work: impl Future<Output = T>) -> Option<T> {
    match select(pin!(work), pin!(stopped)).await {
        Either::Left((done, _)) => Some(done),
        Either::Right(_) => None,
    }
}

pub async fn alongside<T>(endless: impl Future<Output = Infallible>, work: impl Future<Output = T>) -> T {
    match select(pin!(work), pin!(endless)).await {
        Either::Left((done, _)) => done,
        Either::Right((never, _)) => match never {},
    }
}

pub async fn within<T>(ms: f64, work: impl Future<Output = T>) -> Option<T> {
    unless(sleep(ms), work).await
}
