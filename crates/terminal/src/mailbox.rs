use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::future::poll_fn;
use std::task::Poll;

use explorer::Reply;

use crate::keys::Key;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Event {
    Key(Key),
    CompileCommand,
    TestCommand,
    Clear,
    Stop,
    NewProblem,
    Reply(u32, Reply),
}

#[derive(Debug)]
pub(crate) struct Mailbox {
    events: RefCell<VecDeque<Event>>,
    has_news: Cell<bool>,
}

impl Default for Mailbox {
    fn default() -> Self {
        Self { events: RefCell::default(), has_news: Cell::new(true) }
    }
}

impl Mailbox {
    pub(crate) fn put(&self, events: impl IntoIterator<Item = Event>) {
        self.events.borrow_mut().extend(events);
        self.has_news.set(true);
    }

    pub(crate) fn has_news(&self) -> bool {
        self.has_news.replace(false)
    }

    pub(crate) fn take(&self) -> Option<Event> {
        self.events.borrow_mut().pop_front()
    }

    pub(crate) async fn next(&self) -> Event {
        poll_fn(|_| self.take().map_or(Poll::Pending, Poll::Ready)).await
    }
}
