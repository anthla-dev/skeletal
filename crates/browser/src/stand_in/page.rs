use std::cell::Cell;
use std::future::{poll_fn, ready};
use std::task::Poll;

use crate::News;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(clippy::struct_excessive_bools, reason = "each one is something that a browser can or cannot do")]
pub struct Page {
    pub is_online: bool,
    pub is_seen: bool,
    pub keeps_files: bool,
    pub runs_exceptions: bool,
    pub switches_stacks: bool,
    pub shares_memory: bool,
}

const USUAL: Page = Page {
    is_online: true,
    is_seen: true,
    keeps_files: true,
    runs_exceptions: true,
    switches_stacks: true,
    shares_memory: true,
};

thread_local! {
    static PAGE: Cell<Page> = const { Cell::new(USUAL) };
    static CHANGES: News = News::default();
}

pub fn change(change: impl FnOnce(&mut Page)) {
    let mut page = PAGE.get();
    change(&mut page);
    PAGE.set(page);
    CHANGES.with(News::tell);
}

pub fn is_online() -> bool {
    PAGE.get().is_online
}

pub fn runs_exceptions() -> bool {
    PAGE.get().runs_exceptions
}

pub fn switches_stacks() -> bool {
    PAGE.get().switches_stacks
}

pub fn shares_memory() -> bool {
    PAGE.get().shares_memory
}

pub async fn has_cache(_name: &str) -> bool {
    ready(PAGE.get().keeps_files).await
}

pub async fn until_seen() {
    poll_fn(|context| {
        if PAGE.get().is_seen {
            return Poll::Ready(());
        }
        CHANGES.with(|changes| changes.poll_after(changes.count(), context))
    })
    .await;
}

pub async fn until_idle(_longest_ms: u32) {
    ready(()).await;
}
