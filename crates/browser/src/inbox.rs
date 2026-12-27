use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::fmt::{self, Debug, Formatter};
use std::future::poll_fn;
use std::task::{Context, Poll, Waker};

pub struct Inbox<T> {
    letters: RefCell<VecDeque<T>>,
    reader: Cell<Option<Waker>>,
}

impl<T> Default for Inbox<T> {
    fn default() -> Self {
        Self { letters: RefCell::default(), reader: Cell::default() }
    }
}

impl<T> Debug for Inbox<T> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "Inbox({})", self.letters.borrow().len())
    }
}

impl<T> Inbox<T> {
    pub fn put(&self, letter: T) {
        self.letters.borrow_mut().push_back(letter);
        if let Some(reader) = self.reader.take() {
            reader.wake();
        }
    }

    pub fn is_empty(&self) -> bool {
        self.letters.borrow().is_empty()
    }

    pub fn poll_take(&self, context: &Context<'_>) -> Poll<T> {
        if let Some(letter) = self.letters.borrow_mut().pop_front() {
            return Poll::Ready(letter);
        }
        self.reader.set(Some(context.waker().clone()));
        Poll::Pending
    }

    pub async fn take(&self) -> T {
        poll_fn(|context| self.poll_take(context)).await
    }
}
