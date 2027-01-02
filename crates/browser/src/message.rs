use crate::{Bytes, Memory, Module, Text};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Compile,
    Run,
    Clangd,
}

impl Kind {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Compile => "compile",
            Self::Run => "run",
            Self::Clangd => "clangd",
        }
    }
}

#[derive(Debug, Clone)]
pub enum Letter {
    Text(Text),
    Bytes(Bytes),
}

#[derive(Debug, Clone, Default)]
pub struct Message {
    pub text: String,
    pub module: Option<Module>,
    pub memories: Vec<Memory>,
    pub letters: Vec<Letter>,
}

impl From<String> for Message {
    fn from(text: String) -> Self {
        Self { text, ..Self::default() }
    }
}

impl From<Module> for Message {
    fn from(module: Module) -> Self {
        Self { module: Some(module), ..Self::default() }
    }
}

#[derive(Debug, Clone)]
pub enum Heard {
    Said(Message),
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub retry_after: Option<String>,
    pub text: String,
}
