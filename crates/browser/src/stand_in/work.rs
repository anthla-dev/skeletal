use std::cell::RefCell;

use super::text::Text;

thread_local! {
    static KEPT: RefCell<Vec<Text>> = const { RefCell::new(Vec::new()) };
}

pub fn keep(work: &[Text]) {
    KEPT.replace(work.to_vec());
}

pub fn kept() -> Vec<Text> {
    KEPT.with_borrow(Clone::clone)
}

pub fn bookmark(link: &str) -> String {
    format!("javascript:{link}")
}
