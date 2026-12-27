#![forbid(unsafe_code)]

mod code;
mod html;
mod interaction;
mod speed;
mod values;
mod writer;
mod wrong_answer;

use common::REPOSITORY;

use crate::values::Values;
use crate::writer::{Parts, Writer};

pub fn page(manual: &str, clang_version: &str) -> Result<String, String> {
    let Parts { intro, tabs, sections } = Writer::new(manual, Values { clang_version }).write()?;
    Ok(format!(include_str!("page.html"), repository = REPOSITORY, intro = intro, tabs = tabs, sections = sections))
}
