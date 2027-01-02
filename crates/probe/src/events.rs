use judge::Outcome;
use locate::{Place, Span};
use pipe::Transcript;
use problem::CaseId;
use serde::Serialize;
use serde_json::{Value, json};
use services::{CaseResult, CompileResult, HelpEvent, Intelligence, RunEvent, RunSummary};

#[derive(Serialize)]
struct Result<'a> {
    id: Option<usize>,
    transcript: &'a Option<Transcript>,
    crash: &'a [Place<String>],
    hot: &'a [Span<String>],
    #[serde(flatten)]
    outcome: &'a Outcome,
}

pub(crate) fn of_a_run(event: &RunEvent, ids: &[CaseId]) -> Value {
    let place = |id: &CaseId| ids.iter().position(|known| known == id);
    match event {
        RunEvent::Compiled { result: CompileResult { ok, cached, time_ms, output, reason, diagnostics } } => json!({
            "type": "compiled",
            "result": {
                "ok": ok,
                "cached": cached,
                "timeMs": time_ms,
                "output": output,
                "reason": reason,
                "diagnostics": diagnostics,
            },
        }),
        RunEvent::CaseStarted { id } => json!({ "type": "caseStarted", "id": place(id) }),
        RunEvent::CaseFinished { result } => {
            let CaseResult { id, outcome, transcript, crash, hot } = &**result;
            json!({ "type": "caseFinished", "result": Result { id: place(id), transcript, crash, hot, outcome } })
        }
        RunEvent::Sampling => json!({ "type": "sampling" }),
        RunEvent::Sampled { id, hot } => json!({ "type": "sampled", "id": place(id), "hot": hot }),
        RunEvent::Finished { summary } => {
            let RunSummary { verdict, passed, total, max_time_ms, max_memory_kb, first_failed } = summary;
            json!({
                "type": "finished",
                "summary": {
                    "verdict": verdict,
                    "passed": passed,
                    "total": total,
                    "maxTimeMs": max_time_ms,
                    "maxMemoryKb": max_memory_kb,
                    "firstFailed": first_failed.as_ref().and_then(place),
                },
            })
        }
        RunEvent::Failed { message } => json!({ "type": "failed", "message": message }),
    }
}

pub(crate) fn of_help(event: &HelpEvent) -> Value {
    match event {
        HelpEvent::Diagnostics(found) => json!({ "diagnostics": found }),
        HelpEvent::Intelligence(intelligence) => json!({ "intelligence": match intelligence {
            Intelligence::Off => "off",
            Intelligence::Loading => "loading",
            Intelligence::Ready => "ready",
            Intelligence::Failed(why) => why,
        } }),
    }
}
