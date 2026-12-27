use std::cell::Cell;
use std::fmt::{self, Display, Formatter};

use browser::Text;
use common::limits::LIMITS;

thread_local! {
    static MADE: Cell<u32> = const { Cell::new(0) };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CaseId(u32);

impl CaseId {
    fn new() -> Self {
        Self(MADE.replace(MADE.get() + 1))
    }
}

impl Display for CaseId {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Side {
    Input,
    Expected,
}

impl Side {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Input => "input",
            Self::Expected => "expected",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TestCase {
    pub id: CaseId,
    pub input: Text,
    pub expected: Option<Text>,
}

impl TestCase {
    pub fn new(input: Text, expected: Option<Text>) -> Self {
        Self { id: CaseId::new(), input, expected }
    }

    pub fn empty() -> Self {
        Self::new(Text::default(), Some(Text::default()))
    }

    pub fn is_empty(&self) -> bool {
        self.input.is_empty() && self.expected.as_ref().is_none_or(Text::is_empty)
    }

    pub fn text(&self, side: Side) -> Text {
        match side {
            Side::Input => self.input.clone(),
            Side::Expected => self.expected.clone().unwrap_or_default(),
        }
    }

    pub(crate) fn set_text(&mut self, side: Side, text: &Text) {
        let text = text.first_units(LIMITS.case_chars as usize);
        match side {
            Side::Input => self.input = text,
            Side::Expected => self.expected = Some(text),
        }
    }
}
