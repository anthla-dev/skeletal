use common::limits::LIMITS;
use common::text::{bytes, plural};
use explorer::{HOST, on_codeforces};
use judge::{DiffWindow, Verdict};
use locate::Place;
use pipe::{Side as Speaker, TURN_BYTES, Transcript, Turn};
use problem::CaseId;
use services::CaseResult;
use source::Standard;
use view::{Html, Part};

use super::parts::{View, classes, press};
use super::tags::{b, button, code, details, div, em, p, pre, span, summary, table, tbody, td, th, thead, tr};
use crate::App;
use crate::judging::Opinion;
use crate::words::{count, lines, time, tone};

fn muted(text: String) -> View {
    span().class("muted").with(text)
}

fn line_of(row: View, place: &Place<String>, to: u32) -> View {
    let (file, line) = (place.file.clone(), place.line);
    let words = lines(file.as_deref(), line, to);
    let button = button()
        .set("type", "button")
        .class("place")
        .on("click", move |app, _| app.jump_to(file.as_deref(), line))
        .with(words);
    row.with((!place.exact).then_some("the function at ")).with(button)
}

fn crash_places(places: &[Place<String>]) -> Option<View> {
    let first = places.first()?;
    let start = if first.exact { "It stopped on " } else { "It stopped in " };
    let row = places.iter().enumerate().fold(p().class("places"), |row, (at, place)| {
        let before = match at {
            0 => start,
            1 => ", called from ",
            _ => ", from ",
        };
        line_of(row.with(before), place, place.line)
    });
    Some(row.with("."))
}

fn hot_lines(result: &CaseResult) -> Option<View> {
    let last = result.hot.len().checked_sub(1)?;
    let row = result.hot.iter().enumerate().fold(p().class("places"), |row, (at, span)| {
        let before = match at {
            0 => "Most of the time went to ",
            at if at == last => " and ",
            _ => ", ",
        };
        line_of(row.with(before), &span.place, span.to)
    });
    Some(row.with("."))
}

fn diff(diff: &DiffWindow) -> Option<View> {
    let line = |number: Option<usize>, text: &Option<String>| {
        let number = span().set("role", "cell").class("ln").with(number.map(|number| number.to_string()));
        let cell = code().set("role", "cell").class("cell");
        let cell = match text {
            Some(text) => cell.with(text.clone()),
            None => cell.with(em().class("none").with("no line")),
        };
        [number, cell]
    };
    let rows = diff.rows.iter().map(|row| {
        div()
            .set("role", "row")
            .class(classes("diff-row", &[("differs", row.differs), ("anchor", row.anchor)]))
            .with(Vec::from(line(row.expected_no, &row.expected)))
            .with(Vec::from(line(row.actual_no, &row.actual)))
    });
    let column = |name| span().set("role", "columnheader").set("aria-colspan", "2").with(name);
    let (expected, actual) = (count(diff.expected_lines), count(diff.actual_lines));
    let view = div()
        .class("diff")
        .set("role", "table")
        .set("aria-label", "Expected output beside your output")
        .with(div().class("diff-head").set("role", "row").with(column("Expected")).with(column("Your output")))
        .with(rows.collect::<Vec<_>>())
        .with(
            div()
                .class("diff-foot")
                .with(format!("Around the first mismatch. Expected has {expected} lines, yours has {actual}.")),
        );
    (!diff.rows.is_empty()).then_some(view)
}

type Exchange<'a> = [Option<&'a Turn>; 2];

fn exchanges(turns: &[Turn]) -> Vec<Exchange<'_>> {
    let mut exchanges: Vec<Exchange<'_>> = Vec::new();
    for turn in turns {
        match (turn.from, exchanges.last_mut()) {
            (Speaker::Program, _) => exchanges.push([Some(turn), None]),
            (Speaker::Interactor, Some([_, answer @ None])) => *answer = Some(turn),
            (Speaker::Interactor, _) => exchanges.push([None, Some(turn)]),
        }
    }
    exchanges
}

fn said(Turn { text, bytes: size, .. }: &Turn) -> View {
    let cell = td();
    if *size > TURN_BYTES {
        let shown = format!("first {} of {}", bytes(TURN_BYTES.into()), bytes((*size).into()));
        return cell.with(format!("{text}… ")).with(muted(shown));
    }
    match text.strip_suffix('\n') {
        None => cell.with(format!("{text} ")).with(muted("no newline".into())),
        Some("") => cell.with(muted("empty line".into())),
        Some(line) => cell.with(line.to_owned()),
    }
}

fn transcript(Transcript { turns, earlier }: &Transcript, is_open: bool) -> View {
    let size = if *earlier > 0 {
        format!(" last {} of {} messages", count(turns.len()), count(*earlier as usize + turns.len()))
    } else {
        format!(" {}", plural(turns.len(), "message"))
    };
    let rows = exchanges(turns).into_iter().map(|[program, interactor]| {
        let cell = |turn: Option<&Turn>| turn.map_or_else(td, said);
        tr().with(cell(program)).with(cell(interactor))
    });
    let column = |name| th().set("scope", "col").with(name);
    let table = table()
        .with(thead().with(tr().with(column("Your program")).with(column("Interactor"))))
        .with(tbody().with(rows.collect::<Vec<_>>()));
    let transcript =
        div().class("transcript").set("role", "group").set("aria-label", "Transcript").set("tabindex", "0");
    details()
        .flag("open", is_open)
        .with(summary().with("Transcript").with(muted(size)))
        .with((!turns.is_empty()).then(|| transcript.with(table)))
}

fn own_output(result: &CaseResult, about: Option<CaseId>, has_failed: bool) -> Option<View> {
    let outcome = &result.outcome;
    let stdout = outcome.stdout.as_ref().filter(|_| result.transcript.is_none())?;
    let is_unchecked = outcome.verdict == Verdict::Unchecked;
    let is_cut = outcome.stdout_truncated == Some(true);
    let shown = bytes(LIMITS.shown_stdout_chars.into());
    let size = count(outcome.stdout_bytes.unwrap_or_default());
    let size = if is_cut { format!(" {size} bytes, first {shown} shown") } else { format!(" {size} bytes") };
    let printed = pre().class("output").set("tabindex", "0");
    let printed = if stdout.is_empty() {
        printed.with(em().class("none").with("nothing printed"))
    } else {
        printed.with(stdout.clone())
    };
    let use_it = about.filter(|_| is_unchecked).map(|id| {
        let why_not = format!("Only the first {shown} of this output was kept, so it can’t be copied whole");
        press("ghost", move |app| app.use_output(id))
            .flag("disabled", is_cut)
            .set("title", is_cut.then_some(why_not))
            .with("Use as expected output")
    });
    let view = details()
        .flag("open", is_unchecked || has_failed && outcome.diff.is_none())
        .with(summary().with("Your output").with(muted(size)))
        .with(printed)
        .with(use_it);
    Some(view)
}

fn errors(result: &CaseResult) -> Option<View> {
    let outcome = &result.outcome;
    let stderr = outcome.stderr.as_ref().filter(|stderr| !stderr.is_empty())?;
    let is_from_the_compiler = outcome.verdict == Verdict::CompilationError;
    let cut = (outcome.stderr_truncated == Some(true))
        .then(|| muted(format!(" last {}", bytes(LIMITS.shown_stderr_chars.into()))));
    let view = details()
        .flag("open", is_from_the_compiler || outcome.verdict == Verdict::RuntimeError)
        .with(summary().with(if is_from_the_compiler { "Compiler output" } else { "Standard error" }).with(cut))
        .with(pre().class("output stderr").set("tabindex", "0").with(stderr.clone()));
    Some(view)
}

pub(super) fn outcome(place: View, result: &CaseResult, about: Option<CaseId>) -> View {
    let outcome = &result.outcome;
    let has_failed = outcome.verdict.is_failure();
    let reason = |text: &String| p().class("reason").with(text.clone());
    let why = Some(&outcome.reason).filter(|why| !why.is_empty() && outcome.verdict != Verdict::Accepted);
    let message = outcome.check_message.as_ref().filter(|message| !message.is_empty() && has_failed);
    let mut parts: Vec<Html<App>> = Vec::new();
    why.map(reason).add_to(&mut parts);
    message.map(reason).add_to(&mut parts);
    about.and_then(|_| crash_places(&result.crash)).add_to(&mut parts);
    about.and_then(|_| hot_lines(result)).add_to(&mut parts);
    outcome.diff.as_ref().and_then(diff).add_to(&mut parts);
    result.transcript.as_ref().map(|said| transcript(said, has_failed)).add_to(&mut parts);
    own_output(result, about, has_failed).add_to(&mut parts);
    errors(result).add_to(&mut parts);
    place.with(parts)
}

pub(super) fn gcc_opinion(id: CaseId, std: Standard, opinion: &Opinion) -> View {
    let gcc = format!("GCC {}", on_codeforces(std).version);
    let is_waiting = *opinion == Opinion::Waiting;
    let is_asked = *opinion != Opinion::Unasked;
    let result = if let Opinion::Given(result) = opinion { Some(result) } else { None };
    let badge = if is_waiting {
        Some(span().class("badge pending running").with(format!("Running on {HOST}")))
    } else {
        result.map(|result| {
            let verdict = result.outcome.verdict;
            span().class(format!("badge {}", tone(verdict))).with(verdict.label())
        })
    };
    let took = result.and_then(|result| result.outcome.time_ms).map(|ms| span().class("metrics").with(time(ms)));
    let sends = format!(
        "Sends main.cpp, the files it includes and this input to Compiler Explorer ({HOST}), \
         which runs them with {gcc}, as Codeforces does"
    );
    let action = if is_waiting {
        press("ghost", move |app| app.judging.forget_opinion(id)).with("Cancel")
    } else {
        let words = if is_asked { "Check again".into() } else { format!("Check with {gcc}") };
        press("ghost", move |app| app.ask_gcc(id)).set("title", sends).with(words)
    };
    let head =
        div().class("gcc-head").with(is_asked.then(|| b().with(gcc.clone()))).with(badge).with(took).with(action);
    let opinion = div().class("gcc").set("role", "group").set("aria-label", format!("{gcc} on Compiler Explorer"));
    let opinion = opinion.with(head);
    match result {
        Some(result) => outcome(opinion, result, None),
        None => opinion,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_is_beside_its_question() {
        use Speaker::{Interactor, Program};
        let said = [
            (Interactor, "10"),
            (Program, "? 5"),
            (Interactor, "10"),
            (Program, "? 7"),
            (Interactor, "14"),
            (Program, "! 7"),
        ];
        let turns = said.map(|(from, text)| Turn { from, text: text.into(), bytes: 1 });
        let rows = exchanges(&turns).into_iter().map(|row| row.map(|turn| turn.map_or("", |turn| &turn.text)));
        assert_eq!(rows.collect::<Vec<_>>(), [["", "10"], ["? 5", "10"], ["? 7", "14"], ["! 7", ""]]);
    }
}
