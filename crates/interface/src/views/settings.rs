use browser::Text;
use common::limits::LIMITS;
use common::number::show;
use judge::{Checker, DEFAULT_SETTINGS};
use services::Intelligence;
use terminal::DEFAULT_COMMAND;
use view::Part;

use super::parts::{View, press};
use super::tags::{dialog, div, h2, h3, header, input, label, option, p, section, select, span, textarea};
use crate::App;
use crate::dialogs::NumberName;
use crate::layout::Panel;
use crate::prefs::{FONT_SIZES, TAB_SIZES};
use crate::words::count;

const fn switch_of(panel: Panel) -> &'static str {
    match panel {
        Panel::Files => "Explorer: your files in a list (without it, every file has a tab)",
        Panel::Cases => "Test cases: run your code against each case",
        Panel::Output => "Output: the compiler’s warnings and errors from Run",
        Panel::Terminal => "Terminal: compile and run your code with commands",
    }
}

#[derive(Clone, Copy)]
struct Number {
    name: NumberName,
    id: &'static str,
    value: f64,
    least: f64,
    most: f64,
    step: &'static str,
    unit: Option<&'static str>,
    commit: fn(&mut App, f64),
}

impl Number {
    const fn is_whole(&self) -> bool {
        !matches!(self.name, NumberName::Tolerance)
    }
}

fn number(app: &App, number: Number) -> View {
    let Number { name, id, value, least, most, step, unit, commit } = number;
    let is_whole = number.is_whole();
    let read = move |typed: &Text| {
        let number: f64 = typed.read().trim().parse().ok()?;
        ((least..=most).contains(&number) && (!is_whole || number.fract() == 0.0)).then_some(number)
    };
    let typed = app.dialogs.settings.as_ref().and_then(|settings| settings.typed.as_ref());
    let typed = typed.filter(|(field, _)| *field == name).map(|(_, typed)| typed.clone());
    let shown = typed.unwrap_or_else(|| Text::from(&*show(value)));
    let field = input()
        .set("id", id)
        .set("type", "number")
        .class((!is_whole).then_some("wide"))
        .set("min", show(least))
        .set("max", show(most))
        .set("step", step)
        .set("aria-invalid", read(&shown).is_none())
        .value(shown)
        .on("input", move |app, event| {
            let typed = event.here().value();
            let number = read(&typed);
            if let Some(settings) = &mut app.dialogs.settings {
                settings.typed = Some((name, typed));
            }
            if let Some(number) = number {
                commit(app, number);
            }
        })
        .on("blur", |app, _| {
            if let Some(settings) = &mut app.dialogs.settings {
                settings.typed = None;
            }
        });
    span().class("field").with(field).with(unit.map(|unit| span().class("unit").with(unit)))
}

fn name_of(id: &'static str, words: &'static str) -> View {
    label().set("for", id).with(words)
}

fn check(is_on: bool, words: &'static str, act: impl Fn(&mut App, bool) + 'static) -> View {
    let input = input()
        .set("type", "checkbox")
        .checked(is_on)
        .on("change", move |app, event| act(app, event.here().is_checked()));
    label().class("check").with(input).with(words)
}

struct Group {
    id: &'static str,
    title: &'static str,
    what: &'static str,
    is_default: bool,
    reset: fn(&mut App),
}

fn group(Group { id, title, what, is_default, reset }: Group) -> View {
    let hint = if is_default {
        format!("The {what} are already the defaults")
    } else {
        format!("Put the {what} back to the defaults")
    };
    let reset = press("link-button", reset)
        .flag("disabled", is_default)
        .set("title", hint)
        .set("aria-label", format!("Reset to defaults: the {what}"))
        .with("Reset to defaults");
    section()
        .class("settings-group")
        .set("aria-labelledby", id)
        .with(div().class("group-head").with(h3().set("id", id).with(title)).with(reset))
}

fn note(words: impl Part<App>) -> View {
    p().class("settings-note").with(words)
}

fn checkers(app: &App) -> View {
    let options = Checker::ALL.map(|known| option().set("value", known.name()).with(known.label()));
    select()
        .set("id", "set-compare")
        .value(app.problem().settings.checker.name().into())
        .on("change", |app, event| {
            let chosen = event.here().value();
            let known = Checker::ALL.into_iter().find(|known| chosen == Text::from(known.name()));
            if let Some(checker) = known {
                app.edit(|problem| problem.settings.checker = checker);
            }
        })
        .with(Vec::from(options))
}

fn problem_group(app: &App) -> View {
    let settings = app.problem().settings;
    let time = Number {
        name: NumberName::Time,
        id: "set-time",
        value: settings.time_limit_ms.into(),
        least: LIMITS.min_time_ms.into(),
        most: LIMITS.max_time_ms.into(),
        step: "100",
        unit: Some("ms"),
        commit: |app, ms| app.edit(|problem| problem.settings.time_limit_ms = common::number::whole(ms)),
    };
    let memory = Number {
        name: NumberName::Memory,
        id: "set-memory",
        value: settings.memory_limit_mb.into(),
        least: LIMITS.min_memory_mb.into(),
        most: LIMITS.max_memory_mb.into(),
        step: "16",
        unit: Some("MB"),
        commit: |app, mb| app.edit(|problem| problem.settings.memory_limit_mb = common::number::whole(mb)),
    };
    let tolerance = Number {
        name: NumberName::Tolerance,
        id: "set-eps",
        value: settings.eps,
        least: 0.0,
        most: 1.0,
        step: "any",
        unit: None,
        commit: |app, eps| app.edit(|problem| problem.settings.eps = eps),
    };
    let mut fields = div()
        .class("fields")
        .with(name_of("set-time", "Time limit"))
        .with(number(app, time))
        .with(name_of("set-memory", "Memory limit"))
        .with(number(app, memory))
        .with(name_of("set-compare", "Compare output"))
        .with(checkers(app));
    if let Some(example) = app.missing_example() {
        let make = press("link-button", App::make_example).with(format!("Make {} from an example", example.name));
        fields = fields.with(span()).with(make);
    }
    if settings.checker == Checker::Float {
        fields = fields.with(name_of("set-eps", "Tolerance")).with(number(app, tolerance));
    }
    let (slowest, largest) = (count(LIMITS.max_time_ms as usize), LIMITS.max_memory_mb);
    group(Group {
        id: "settings-problem",
        title: "This problem",
        what: "limits and output check",
        is_default: settings == DEFAULT_SETTINGS,
        reset: |app| app.edit(|problem| problem.settings = DEFAULT_SETTINGS),
    })
    .with(note(format!("Time limit up to {slowest} ms, memory limit up to {largest} MB.")))
    .with(fields)
}

fn clangd_note(intelligence: &Intelligence) -> String {
    match intelligence {
        Intelligence::Ready => "clangd is ready.".into(),
        Intelligence::Failed(message) => {
            format!("clangd stopped. Turn it off and on again to restart it. What went wrong: {message}")
        }
        Intelligence::Off | Intelligence::Loading => "clangd is starting. It downloads 14 MB the first time and then \
                                                      takes about 20 s to read the standard headers. Runs are slower \
                                                      until about 15 s after that."
            .into(),
    }
}

fn tab_sizes(app: &App) -> View {
    let choice = |size: u32| {
        let input = input()
            .set("type", "radio")
            .set("name", "tab-size")
            .checked(app.prefs.tab_size == size)
            .on("change", move |app, _| app.set_prefs(|prefs| prefs.tab_size = size));
        label().with(input).with(format!("{size} spaces"))
    };
    div()
        .class("choices")
        .set("role", "radiogroup")
        .set("aria-labelledby", "set-tab-label")
        .with(Vec::from(TAB_SIZES.map(choice)))
}

fn command(app: &App) -> View {
    let shown = app.prefs.compile_command.as_deref().unwrap_or(DEFAULT_COMMAND);
    let area = textarea()
        .set("id", "set-command")
        .set("rows", "5")
        .set("spellcheck", false)
        .set("maxlength", LIMITS.command_chars)
        .set("placeholder", DEFAULT_COMMAND)
        .value(shown.into())
        .on("input", |app, event| {
            let typed = event.here().value().read();
            app.set_prefs(|prefs| prefs.compile_command = (typed != DEFAULT_COMMAND).then_some(typed));
        });
    let key = app.platform.modifier_key();
    let hint = format!("{key}+Shift+B types this in the terminal, on one line. Press Enter there to run it.");
    span().class("field-stack").with(area).with(span().class("unit").with(hint))
}

fn editor_group(app: &App) -> View {
    let prefs = &app.prefs;
    let is_usual_size = prefs.font_size == app.platform.font_size();
    let font_size = Number {
        name: NumberName::FontSize,
        id: "set-font",
        value: prefs.font_size.into(),
        least: FONT_SIZES.0.into(),
        most: FONT_SIZES.1.into(),
        step: "1",
        unit: Some(if is_usual_size { "px, default" } else { "px" }),
        commit: |app, size| app.set_prefs(|prefs| prefs.font_size = common::number::whole(size)),
    };
    let template = span()
        .class("field")
        .with(press("ghost", App::edit_template).with("Edit template"))
        .with(span().class("unit").with(if prefs.template.is_none() { "Default" } else { "Custom" }));
    let fields = div()
        .class("fields")
        .with(span().class("field-label").set("id", "set-tab-label").with("Tab size"))
        .with(tab_sizes(app))
        .with(name_of("set-font", "Font size"))
        .with(number(app, font_size))
        .with(span().class("field-label").with("Starting template"))
        .with(template)
        .with(name_of("set-command", "g++ command").class("field-top"))
        .with(command(app));
    let clangd = prefs.clangd.then(|| note(clangd_note(&app.intelligence)).set("role", "status"));
    group(Group {
        id: "settings-editor",
        title: "Editor",
        what: "editor settings",
        is_default: *prefs == app.first_prefs(),
        reset: App::reset_prefs,
    })
    .with(note("The defaults are VS Code’s, except for autocomplete, the minimap and the tab size."))
    .with(check(prefs.autocomplete, "Autocomplete suggestions while typing", |app, is_on| {
        app.set_prefs(|prefs| prefs.autocomplete = is_on);
    }))
    .with(check(prefs.closes_brackets, "Close brackets and quotes automatically", |app, is_on| {
        app.set_prefs(|prefs| prefs.closes_brackets = is_on);
    }))
    .with(check(prefs.minimap, "Show the minimap beside the code", |app, is_on| {
        app.set_prefs(|prefs| prefs.minimap = is_on);
    }))
    .with(check(prefs.squiggles, "Underline errors and warnings as you type", |app, is_on| {
        app.set_prefs(|prefs| prefs.squiggles = is_on);
    }))
    .with(check(
        prefs.clangd,
        "Code intelligence with clangd: completions, hover and go to definition",
        |app, is_on| {
            app.set_prefs(|prefs| prefs.clangd = is_on);
        },
    ))
    .with(clangd)
    .with(fields)
}

fn panels_group(app: &App) -> View {
    let switch = |panel| check(app.dock.has(panel), switch_of(panel), move |app, is_on| app.turn_panel(panel, is_on));
    group(Group {
        id: "settings-layout",
        title: "Panels",
        what: "panels and their layout",
        is_default: app.dock.is_untouched(),
        reset: App::reset_panels,
    })
    .with(note(
        "Turn on the panels you use; the editor always stays. Drag a panel’s tab to move it between the left, right \
         and bottom, or right-click it. The arrow on each one folds it away.",
    ))
    .with(Vec::from(Panel::ALL.map(switch)))
}

pub(super) fn settings_dialog(app: &App) -> View {
    let close = |app: &mut App| app.dialogs.settings = None;
    let is_open = app.dialogs.settings.is_some();
    let body = is_open.then(|| {
        let head = header()
            .class("settings-head")
            .with(h2().set("id", "settings-title").with("Settings"))
            .with(press("ghost", close).with("Done"));
        div()
            .class("settings-body")
            .with(head)
            .with(note("Settings last until you close or reload the page."))
            .with(problem_group(app))
            .with(editor_group(app))
            .with(panels_group(app))
    });
    dialog()
        .class("settings")
        .set("aria-labelledby", "settings-title")
        .open(is_open)
        .on("close", move |app, _| close(app))
        .on("click", move |app, event| {
            if event.target().as_ref() == Some(event.here()) {
                close(app);
            }
        })
        .with(body)
}
