use browser::{Event, Text};
use common::files::SOURCE;
use problem::Tab;
use view::Focus;

use super::parts::{Icon, View, classes, icon, step_focus, tab_icon};
use super::tags::{button, div, input, li, p, span, ul};
use crate::App;
use crate::app::{Renaming, Wanted};
use crate::words::{by_name, count};

pub(super) fn name_input(app: &App, renaming: &Renaming) -> View {
    let Renaming { name, typed, .. } = renaming;
    let complaint = app.complaint(renaming);
    let before_the_ending = name.rfind('.').filter(|&at| at > 0).unwrap_or(name.len());
    let input = input()
        .class("rename-input")
        .set("aria-label", format!("New name for {name}"))
        .set("aria-invalid", complaint.as_ref().map(|_| true))
        .set("spellcheck", false)
        .value(Text::from(&**typed))
        .focus(app.wants(&Wanted::NewName).map(|_| Focus::Selecting(before_the_ending)))
        .on("input", |app, event| {
            if let Some(renaming) = &mut app.renaming {
                renaming.typed = event.here().value().read();
            }
        })
        .on("keydown", |app, event| {
            event.stop();
            match &*event.key() {
                "Enter" if app.renaming.as_ref().is_some_and(|renaming| app.complaint(renaming).is_none()) => {
                    app.finish_renaming();
                }
                "Escape" => app.renaming = None,
                _ => {}
            }
        })
        .on("blur", |app, _| app.finish_renaming());
    let stop = |_: &mut App, event: &Event| event.stop();
    span()
        .class("rename")
        .on("click", stop)
        .on("dblclick", stop)
        .with(input)
        .with(complaint.map(|complaint| span().class("rename-error").set("role", "alert").with(complaint)))
}

fn file_action(name: &str, shown: Icon, title: &'static str, what: &str, act: fn(&mut App, &str)) -> View {
    let about = name.to_owned();
    button()
        .set("type", "button")
        .class("area-action")
        .set("title", title)
        .set("aria-label", format!("{what} {name}"))
        .on("click", move |app, event| {
            event.stop();
            act(app, &about);
        })
        .with(icon(shown))
}

fn file_actions(name: &str) -> View {
    span()
        .class("explorer-actions")
        .with(file_action(name, Icon::Edit, "Rename (F2)", "Rename", |app, name| app.start_renaming(name, false)))
        .with(file_action(name, Icon::Trash, "Delete", "Delete", App::delete_file))
}

fn row(app: &App, tab: &Tab, text: &Text, active: &Tab) -> View {
    let (name, is_active) = (tab.to_string(), tab == active);
    let title = match tab {
        Tab::Source => format!("{SOURCE}, your solution"),
        _ => format!("{name}, {} characters", count(text.units())),
    };
    let renaming = app.renaming.as_ref().filter(|renaming| !renaming.is_in_a_tab && renaming.name == name);
    let has_actions = *tab != Tab::Source && renaming.is_none();
    let [clicked, typed] = [(); 2].map(|()| tab.clone());
    let label =
        renaming.map_or_else(|| span().class("explorer-name").with(name.clone()), |renaming| name_input(app, renaming));
    li().key(name.clone())
        .set("role", "treeitem")
        .set("aria-selected", is_active)
        .set("tabindex", "0")
        .class(classes("explorer-row", &[("active", is_active)]))
        .set("title", title)
        .on("click", move |app, _| app.open_tab(clicked.clone()))
        .on("keydown", move |app, event| hear_row_key(app, event, &typed))
        .with(tab_icon(tab))
        .with(label)
        .with(has_actions.then(|| file_actions(&name)))
}

fn hear_row_key(app: &mut App, event: &Event, tab: &Tab) {
    if app.renaming.is_some() || event.target().as_ref() != Some(event.here()) {
        return;
    }
    match (&*event.key(), tab) {
        ("Enter", _) => {
            event.prevent();
            app.open_tab(tab.clone());
        }
        ("F2", Tab::File(name)) => app.start_renaming(name, false),
        ("Delete", Tab::File(name)) => app.delete_file(name),
        _ => {}
    }
}

pub(super) fn files(app: &App) -> View {
    let (problem, active) = (app.problem(), app.shown_tabs().active);
    let mut files: Vec<_> = problem.files.iter().collect();
    files.sort_unstable_by(|(one, _), (other, _)| by_name(one, other));
    let hint = files.is_empty().then(|| {
        p().class("view-empty explorer-hint").with(format!(
            "Add a test input with New file. It opens as in1 beside {SOURCE}, and the terminal can read it: ./main < in1"
        ))
    });
    let rows = files.into_iter().map(|(name, text)| row(app, &Tab::File(name.into()), text, &active));
    let list = ul()
        .set("role", "tree")
        .set("aria-label", "Files")
        .on("keydown", step_focus("treeitem", "ArrowUp", "ArrowDown"))
        .with(row(app, &Tab::Source, &problem.source, &active))
        .with(rows.collect::<Vec<_>>());
    div().class("explorer").with(list).with(hint)
}
