use common::number::show;
use common::text::plural;
use source::Severity;

use super::parts::{View, classes};
use super::tags::{button, li, p, pre, span, ul};
use crate::App;
use crate::layout::Panel;
use crate::words::place;

const EMPTY: &str = "Press Run, and compiler warnings and errors show up here.";
const EMPTY_WITHOUT_CASES: &str = "Run is off because Test cases is turned off in Settings. \
                                   Turn it on, press Run, and compiler warnings and errors show up here.";

pub(super) fn output(app: &App, panel: View) -> View {
    let Some(compile) = &app.judging.run.compile else {
        let hint = if app.dock.has(Panel::Cases) { EMPTY } else { EMPTY_WITHOUT_CASES };
        return panel.with(p().class("view-empty").with(hint));
    };
    let result = match (&compile.reason, compile.ok, compile.cached) {
        (_, true, true) => "Cached build".into(),
        (_, true, false) => format!("Built in {} ms", show(compile.time_ms)),
        (Some(reason), false, _) => format!("Compilation failed: {reason}"),
        (None, false, _) => "Compilation failed".into(),
    };
    let errors = compile.diagnostics.iter().filter(|found| found.severity == Severity::Error).count();
    let warnings = compile.diagnostics.len() - errors;
    let has_nothing_to_say = compile.ok && compile.output.is_empty();
    let summary = [
        Some(result),
        (errors > 0).then(|| plural(errors, "error")),
        (warnings > 0).then(|| plural(warnings, "warning")),
        has_nothing_to_say.then(|| "no warnings".into()),
    ];
    let summary = summary.into_iter().flatten().collect::<Vec<_>>().join(" · ");
    let found = compile.diagnostics.iter().map(|found| {
        let (file, line) = (found.file.clone(), found.line);
        let jump = button()
            .set("type", "button")
            .on("click", move |app, _| app.jump_to(file.as_deref(), line))
            .with(place(found.file.as_deref(), line));
        let tone = if found.severity == Severity::Error { "error" } else { "warning" };
        li().class(tone).with(jump).with(span().with(found.message.clone()))
    });
    let found: Vec<_> = found.collect();
    panel
        .with(p().class(classes("output-summary", &[("failed", !compile.ok)])).with(summary))
        .with((!found.is_empty()).then(|| ul().class("diags").with(found)))
        .with((!compile.output.is_empty()).then(|| pre().with(compile.output.clone())))
}
