use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::future::poll_fn;
use std::task::{Poll, Waker};

#[derive(Debug, Default)]
pub(crate) struct Turns {
    line: RefCell<BTreeMap<u64, Option<Waker>>>,
    given: Cell<u64>,
}

impl Turns {
    pub(crate) fn join(&self) -> Turn<'_> {
        let number = self.given.get();
        self.given.set(number + 1);
        self.line.borrow_mut().insert(number, None);
        Turn { turns: self, number }
    }

    pub(crate) fn is_free(&self) -> bool {
        self.line.borrow().is_empty()
    }
}

#[derive(Debug)]
pub(crate) struct Turn<'a> {
    turns: &'a Turns,
    number: u64,
}

impl Turn<'_> {
    pub(crate) async fn comes(&self) {
        poll_fn(|context| {
            let mut line = self.turns.line.borrow_mut();
            if line.keys().next() == Some(&self.number) {
                return Poll::Ready(());
            }
            line.insert(self.number, Some(context.waker().clone()));
            Poll::Pending
        })
        .await;
    }
}

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        let mut line = self.turns.line.borrow_mut();
        line.remove(&self.number);
        if let Some(waiting) = line.values_mut().next().and_then(Option::take) {
            waiting.wake();
        }
    }
}
