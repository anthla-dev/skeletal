use crate::Text;

#[derive(Debug, Clone, PartialEq)]
pub enum Edited {
    Text(Text),
    Cursor(usize),
    Command(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    pub about: String,
    pub trigger: Option<String>,
    pub line: u32,
    pub column: u32,
}
