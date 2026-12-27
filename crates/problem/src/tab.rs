use std::fmt::{self, Display, Formatter};

use common::files::SOURCE;

use crate::{CaseId, Side};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tab {
    Source,
    File(String),
    Case(CaseId, Side),
}

impl Tab {
    pub fn named(name: &str) -> Self {
        if name == SOURCE { Self::Source } else { Self::File(name.into()) }
    }
}

impl Display for Tab {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Source => formatter.write_str(SOURCE),
            Self::File(name) => formatter.write_str(name),
            Self::Case(id, side) => write!(formatter, "case/{id}/{}", side.name()),
        }
    }
}
