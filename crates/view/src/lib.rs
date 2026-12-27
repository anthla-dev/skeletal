#![forbid(unsafe_code)]

mod html;
mod page;
mod patch;
mod write;

pub use html::{Element, Focus, Html, Memo, Part, Value, memo};
pub use page::{App, Link, Page};
