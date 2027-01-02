use common::limits::LIMITS;
use judge::{Checker, DEFAULT_SETTINGS, Outcome, Verdict};
use problem::{CaseId, Problem, Side, TestCase};
use services::{CaseResult, RunSummary};
use source::Standard;
use view::{Html, Part, memo};

use super::case_text::{Field, field};
use super::parts::{Icon, View, icon, press};
use super::results::{gcc_opinion, outcome};
use super::tags::{div, h2, h3, header, p, section, span};
use crate::App;
use crate::app::Wanted;
use crate::judging::Opinion;
use crate::run::{CaseState, Phase, Run, Scope};
use crate::shared::Shared;
use crate::typing::LastEdit;
use crate::words::{memory, standard, time, tone, with_last_words_together};

#[derive(Debug, PartialEq)]
struct Card {
    number: usize,
    test: TestCase,
    state: Option<CaseState>,
    can_be_removed: bool,
    checker: Checker,
    std: Standard,
    opinion: Opinion,
    edits: [Option<LastEdit>; 2],
    wanted: Option<Wanted>,
}

fn head(card: &Card) -> View {
    let id = card.test.id;
    let badge = card.state.as_ref().map(|state| match state {
        CaseState::Queued => span().class("badge pending").with("Queued"),
        CaseState::Running => span().class("badge pending running").with("Running"),
        CaseState::Done(result) => {
            let verdict = result.outcome.verdict;
            span().class(format!("badge {}", tone(verdict))).with(verdict.label())
        }
    });
    let measured = card.state.as_ref().and_then(CaseState::result).map(|result| &result.outcome);
    let metrics = measured.and_then(|outcome| outcome.time_ms.zip(outcome.memory_kb)).map(|(ms, kb)| {
        span()
            .class("metrics")
            .with(span().set("title", "Wall-clock run time in your browser").with(time(ms)))
            .with(span().set("title", "Peak program memory, not counting the reserved stack").with(memory(kb)))
    });
    let remove = card
        .can_be_removed
        .then(|| press("ghost", move |app| app.remove_case(id)).set("title", "Remove this case").with("Remove"));
    let run = press("ghost", move |app| app.run_cases(Scope::One(id))).set("title", "Run only this case").with("Run");
    header()
        .class("case-head")
        .with(h3().with(format!("Case {}", card.number)))
        .with(badge)
        .with(metrics)
        .with(span().class("case-actions").with(run).with(remove))
}

fn texts(card: &Card) -> View {
    let Card { test, checker, .. } = card;
    let judged_by = match checker {
        Checker::Custom => Some("checker"),
        Checker::Interactive => Some("interactor"),
        _ => None,
    };
    let input = if *checker == Checker::Interactive { "Input, for the interactor as input.txt" } else { "Input" };
    let expected =
        judged_by.map_or_else(|| "Expected output".into(), |judge| format!("Answer, for the {judge} as answer.txt"));
    let placeholder = if judged_by.is_some() { "Optional" } else { "Leave empty to run without checking" };
    let [last_input, last_expected] = card.edits.clone();
    let wants_focus = |side| card.wanted == Some(Wanted::CaseText(test.id, side));
    let field = |side, label, placeholder, last| {
        field(Field {
            id: test.id,
            side,
            label,
            text: test.text(side),
            placeholder,
            last,
            wants_focus: wants_focus(side),
        })
    };
    div().class("io").with(field(Side::Input, input.into(), None, last_input)).with(field(
        Side::Expected,
        expected,
        Some(placeholder),
        last_expected,
    ))
}

fn draw_card(card: &Card) -> View {
    let Card { test, state, .. } = card;
    let result = state.as_ref().and_then(CaseState::result);
    let tone = match state {
        None => "tone-idle",
        Some(CaseState::Queued) => "tone-queued",
        Some(CaseState::Running) => "tone-running",
        Some(CaseState::Done(result)) => tone(result.outcome.verdict),
    };
    let result = result.map(|result| {
        let shown = outcome(div().class("result"), result, Some(test.id));
        shown.with((card.checker != Checker::Interactive).then(|| gcc_opinion(test.id, card.std, &card.opinion)))
    });
    section()
        .class(format!("case {tone}"))
        .set("aria-label", format!("Case {}", card.number))
        .reveal(card.wanted == Some(Wanted::Case(test.id)))
        .with(head(card))
        .with(texts(card))
        .with(result)
}

pub(crate) fn judged_case(test: TestCase, outcome: Outcome) -> View {
    let result = CaseResult::of(test.id, outcome);
    draw_card(&Card {
        number: 1,
        test,
        state: Some(CaseState::Done(Shared::new(result))),
        can_be_removed: false,
        checker: DEFAULT_SETTINGS.checker,
        std: Standard::Cpp23,
        opinion: Opinion::Unasked,
        edits: [None, None],
        wanted: None,
    })
}

fn card(app: &App, number: usize, test: &TestCase) -> Html<App> {
    let (problem, id) = (app.problem(), test.id);
    let is_here = |wanted: &&Wanted| matches!(wanted, Wanted::Case(about) | Wanted::CaseText(about, _) if *about == id);
    let card = Card {
        number,
        test: test.clone(),
        state: app.judging.run.cases.get(&id).cloned(),
        can_be_removed: problem.tests.len() > 1,
        checker: problem.settings.checker,
        std: problem.std,
        opinion: app.judging.opinion(id),
        edits: [Side::Input, Side::Expected].map(|side| app.edits.get(&(id, side)).cloned()),
        wanted: app.wanted.as_ref().filter(is_here).cloned(),
    };
    memo(id.to_string(), card, draw_card)
}

struct Headline {
    tone: &'static str,
    title: String,
    more: String,
}

impl Headline {
    fn new(tone: &'static str, title: impl Into<String>, more: impl Into<String>) -> Self {
        Self { tone, title: title.into(), more: more.into() }
    }
}

fn place_of(problem: &Problem, id: Option<CaseId>) -> Option<usize> {
    let at = problem.tests.iter().position(|test| Some(test.id) == id)?;
    Some(at + 1)
}

fn verdict_line(problem: &Problem, run: &Run, summary: &RunSummary) -> Headline {
    let RunSummary { verdict, passed, total, max_time_ms, max_memory_kb, first_failed } = summary;
    let (slowest, peak) = (time(*max_time_ms), memory(*max_memory_kb));
    let stats = format!("{passed} of {total} accepted. Slowest {slowest}, peak {peak}.");
    let (tone, label) = (tone(*verdict), verdict.label());
    match verdict {
        Verdict::CompilationError => {
            let why = run.why_not_compiled();
            Headline::new(tone, label, why.unwrap_or_else(|| "See the compiler output below the editor.".into()))
        }
        Verdict::Accepted => Headline::new(tone, label, stats),
        Verdict::Slow => Headline::new(tone, label, format!("{stats} That is over the time limit.")),
        Verdict::Unchecked => {
            Headline::new(tone, "Finished", format!("{stats} Cases without expected output were only run."))
        }
        Verdict::Skipped => {
            Headline::new(tone, "Stopped", format!("{stats} The run stopped before every case finished."))
        }
        _ => match place_of(problem, *first_failed) {
            Some(number) => Headline::new(tone, format!("{label} on case {number}"), stats),
            None => Headline::new(tone, label, stats),
        },
    }
}

fn headline(app: &App) -> Headline {
    let (problem, run) = (app.problem(), &app.judging.run);
    let language = || format!("{} ({}, in your browser)", standard(problem.std), app.compiler);
    if let Some(error) = &run.error {
        return Headline::new("tone-ie", "Run failed", &**error);
    }
    match (run.phase, &run.summary) {
        (Phase::Compiling, _) => Headline::new("tone-pending", "Compiling", language()),
        (Phase::Running, _) => {
            let (number, total) = run.progress();
            Headline::new("tone-pending", format!("Running case {number} of {total}"), language())
        }
        (Phase::Sampling, _) => {
            Headline::new("tone-pending", "Finding the slow lines", "It runs again and notes where it is.")
        }
        (Phase::Done, Some(summary)) => verdict_line(problem, run, summary),
        _ => {
            let key = app.platform.modifier_key();
            let keys = format!("{key}+Enter runs every case. {key}+Shift+Enter reruns the ones that failed.");
            Headline::new("tone-idle", "Not run yet", keys)
        }
    }
}

fn verdict_strip(app: &App) -> View {
    let Headline { tone, title, more } = headline(app);
    let strip = div()
        .class(format!("strip {tone}"))
        .set("aria-live", "polite")
        .with(h2().with(title))
        .with(p().with(with_last_words_together(&more)));
    div().class("strip-wrap").with(strip)
}

pub(super) fn cases(app: &App, panel: View) -> View {
    let (tests, keys) = (&app.problem().tests, format!("{}+Enter", app.platform.modifier_key()));
    let run = if app.judging.run.is_busy() {
        press("run stop", |app| app.judging.stop()).with(icon(Icon::DebugStop)).with("Stop")
    } else {
        press("run", |app| app.run_cases(Scope::All))
            .set("title", keys.clone())
            .with(icon(Icon::Play))
            .with("Run all cases")
    };
    let is_full = tests.len() >= LIMITS.max_cases as usize;
    let add = press("ghost", App::add_case)
        .flag("disabled", is_full)
        .set("title", is_full.then(|| format!("A problem can have at most {} cases", LIMITS.max_cases)))
        .with("Add case");
    let mut cards = Vec::new();
    for (number, test) in (1..).zip(tests) {
        card(app, number, test).add_to(&mut cards);
    }
    panel
        .with(div().class("cases-toolbar").with(run).with(span().class("toolbar-hint").with(keys)))
        .with(verdict_strip(app))
        .with(div().class("cases").with(cards).with(div().class("cases-foot").with(add)))
}
