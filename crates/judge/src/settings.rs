use serde::Serialize;

use crate::compare::Checker;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub time_limit_ms: u32,
    pub memory_limit_mb: u32,
    pub checker: Checker,
    pub eps: f64,
}

pub const DEFAULT_SETTINGS: Settings =
    Settings { time_limit_ms: 2000, memory_limit_mb: 256, checker: Checker::Tokens, eps: 1e-6 };
