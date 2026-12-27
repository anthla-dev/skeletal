use judge::{Outcome, Verdict};
use locate::{Place, Span};
use pipe::Transcript;
use serde::Serialize;
use source::Diagnostic;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CompileResult {
    pub ok: bool,
    pub cached: bool,
    pub time_ms: f64,
    pub output: String,
    pub reason: Option<String>,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct CaseResult {
    pub id: String,
    #[serde(flatten)]
    pub outcome: Outcome,
    #[cfg_attr(feature = "typescript", ts(optional = nullable))]
    pub transcript: Option<Transcript>,
    #[cfg_attr(feature = "typescript", ts(as = "Option<_>", optional))]
    pub crash: Vec<Place<String>>,
    #[cfg_attr(feature = "typescript", ts(as = "Option<_>", optional))]
    pub hot: Vec<Span<String>>,
}

impl CaseResult {
    pub(crate) fn of(id: String, outcome: Outcome) -> Self {
        Self { id, outcome, transcript: None, crash: Vec::new(), hot: Vec::new() }
    }

    pub(crate) fn skipped(id: String, why: impl Into<String>) -> Self {
        Self::of(id, Outcome::only(Verdict::Skipped, why))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RunSummary {
    pub verdict: Verdict,
    pub passed: usize,
    pub total: usize,
    pub max_time_ms: f64,
    pub max_memory_kb: f64,
    pub first_failed: Option<String>,
}

impl RunSummary {
    pub(crate) fn of(results: &[CaseResult]) -> Self {
        let verdicts: Vec<_> = results.iter().map(|result| result.outcome.verdict).collect();
        let most = |value: fn(&Outcome) -> Option<f64>| {
            results.iter().filter_map(|result| value(&result.outcome)).fold(0.0, f64::max)
        };
        Self {
            verdict: Verdict::of_all(&verdicts),
            passed: verdicts.iter().filter(|verdict| verdict.is_accepted()).count(),
            total: results.len(),
            max_time_ms: most(|outcome| outcome.time_ms),
            max_memory_kb: most(|outcome| outcome.memory_kb),
            first_failed: results.iter().find(|result| result.outcome.verdict.is_failure()).map(|r| r.id.clone()),
        }
    }

    pub(crate) fn not_compiled(total: usize) -> Self {
        Self { verdict: Verdict::CompilationError, total, ..Self::of(&[]) }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum RunEvent {
    Compiled { result: CompileResult },
    CaseStarted { id: String },
    CaseFinished { result: Box<CaseResult> },
    Sampling,
    Sampled { id: String, hot: Vec<Span<String>> },
    Finished { summary: RunSummary },
    Failed { message: String },
}
