#![forbid(unsafe_code)]

mod code;
mod facts;
mod lexer;
mod messages;
mod scopes;
mod standard;

pub use code::Code;
pub use facts::{Facts, facts, included};
pub use lexer::{Lexer, Token};
pub use messages::{Diagnostic, Log, Severity, read_log};
pub use scopes::{Scope, ScopeKind, enclosing};
pub use standard::Standard;
