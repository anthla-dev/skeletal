#![forbid(unsafe_code)]

mod facts;
mod lexer;
mod messages;
mod scopes;
mod standard;

pub use facts::{Facts, facts, included};
pub use lexer::{Lexer, Token};
pub use messages::{Log, Message, Severity, read_log};
pub use scopes::{Scope, ScopeKind, enclosing};
pub use standard::Standard;
