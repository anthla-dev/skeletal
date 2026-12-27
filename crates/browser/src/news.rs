use std::cell::{Cell, RefCell};
use std::future::poll_fn;
use std::task::{Context, Poll, Waker};

#[derive(Debug, Default)]
pub struct News {
    count: Cell<u64>,
    waiting: RefCell<Vec<Waker>>,
}

impl News {
    pub fn count(&self) -> u64 {
        self.count.get()
    }

    pub fn tell(&self) {
        self.count.update(|count| count + 1);
        for waiting in self.waiting.take() {
            waiting.wake();
        }
    }

    pub fn poll_after(&self, seen: u64, context: &Context<'_>) -> Poll<()> {
        if self.count.get() != seen {
            return Poll::Ready(());
        }
        let mut waiting = self.waiting.borrow_mut();
        if !waiting.iter().any(|known| known.will_wake(context.waker())) {
            waiting.push(context.waker().clone());
        }
        Poll::Pending
    }

    pub async fn after(&self, seen: u64) {
        poll_fn(|context| self.poll_after(seen, context)).await;
    }
}
