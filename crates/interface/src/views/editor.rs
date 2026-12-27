use browser::Event;
use common::files::SOURCE;
use common::limits::LIMITS;
use problem::Tab;
use source::ScopeKind;

use super::files::name_input;
use super::parts::{Icon, View, classes, icon, press, step_focus, styled_icon, tab_icon};
use super::tags::{div, nav, span};
use crate::App;
use crate::app::Wanted;
use crate::dock::{Drop, edge_near};
use crate::tabs::title;

fn drop_zone(app: &App) -> View {
    let near = match app.dock.drop {
        Some(Drop::BesideEditor(edge)) => Some(edge),
        _ => None,
    };
    div()
        .class("edge-overlay")
        .on("dragover", |app, event| {
            event.stop();
            let near = edge_near(event.here(), event.position());
            if near.is_some() {
                event.allow_drop();
            }
            app.dock.drop = near.map(Drop::BesideEditor);
        })
        .on("drop", |app, event| {
            event.prevent();
            event.stop();
            app.dock.drop_here();
        })
        .with(near.map(|edge| {
            div()
                .class(format!("edge-zone edge-{}", edge.id()))
                .with(span().with(format!("Move to the {}", edge.title())))
        }))
}

fn hint(tab: &Tab, title: &str) -> String {
    match tab {
        Tab::Source => format!("{SOURCE}, your solution. The terminal compiles it with g++ {SOURCE}"),
        Tab::File(name) => format!("{name}. Double-click to rename"),
        Tab::Case(..) => format!("{title}. Closing this tab keeps the case"),
    }
}

fn hear_tab_key(app: &mut App, event: &Event, tab: &Tab) {
    if app.renaming.is_some() || event.target().as_ref() != Some(event.here()) {
        return;
    }
    match (&*event.key(), tab) {
        ("Enter" | " ", _) => {
            event.prevent();
            app.open_tab(tab.clone());
        }
        ("F2", Tab::File(name)) => app.start_renaming(name, true),
        ("Delete", Tab::File(_) | Tab::Case(..)) => {
            app.close_tab(tab);
            if !app.shown_tabs().open.contains(tab) {
                app.wanted = Some(Wanted::OpenTab);
            }
        }
        _ => {}
    }
}

fn close_button(tab: &Tab, title: &str) -> Option<View> {
    let what = match tab {
        Tab::Source => return None,
        Tab::File(_) => "Delete",
        Tab::Case(..) => "Close",
    };
    let closed = tab.clone();
    let button = span()
        .class("tab-close")
        .set("aria-hidden", true)
        .set("title", format!("{what} {title}"))
        .on("click", move |app, event| {
            event.stop();
            app.close_tab(&closed);
        })
        .with(icon(Icon::Close));
    Some(button)
}

fn editor_tab(app: &App, tabs: &[&Tab], at: usize, active: &Tab) -> Option<View> {
    let tab = *tabs.get(at)?;
    let before = at.checked_sub(1).and_then(|at| tabs.get(at)).copied();
    let is_selected = tab == active;
    let title = title(app.problem(), tab);
    let class = classes(
        "editor-tab",
        &[
            ("before-active", !is_selected && tabs.get(at + 1) == Some(&active)),
            ("after-active", !is_selected && before == Some(active)),
            ("separated", !is_selected && before.is_some_and(|before| before != active)),
        ],
    );
    let keys = match tab {
        Tab::Source => None,
        Tab::File(_) => Some("F2 Delete"),
        Tab::Case(..) => Some("Delete"),
    };
    let name = match (tab, &app.renaming) {
        (Tab::File(name), Some(renaming)) if renaming.is_in_a_tab && renaming.name == *name => {
            name_input(app, renaming)
        }
        _ => span().class("tab-name").with(title.clone()),
    };
    let [clicked, pressed, renamed, typed] = [(); 4].map(|()| tab.clone());
    let drawn = div()
        .key(tab.to_string())
        .class(class)
        .set("role", "tab")
        .set("aria-selected", is_selected)
        .set("aria-keyshortcuts", keys)
        .set("tabindex", if is_selected { "0" } else { "-1" })
        .set("title", hint(tab, &title))
        .focus(app.wants(&Wanted::OpenTab).filter(|_| is_selected))
        .on("click", move |app, _| app.open_tab(clicked.clone()))
        .on("mousedown", move |app, event| {
            if event.button() == 1 && pressed != Tab::Source {
                event.prevent();
                app.close_tab(&pressed);
            }
        })
        .on("dblclick", move |app, _| {
            if let Tab::File(name) = &renamed {
                app.start_renaming(name, true);
            }
        })
        .on("keydown", move |app, event| hear_tab_key(app, event, &typed))
        .with(tab_icon(tab))
        .with(name)
        .with(close_button(tab, &title));
    Some(drawn)
}

fn editor_tabs(app: &App, open: &[Tab], active: &Tab) -> View {
    let tabs: Vec<_> = [&Tab::Source].into_iter().chain(open).collect();
    let can_make_a_file = app.can_make_a_file();
    let new_file = if can_make_a_file {
        "New file for a test input (in1, in2, …)".into()
    } else {
        format!("A problem can have at most {} files", LIMITS.max_files)
    };
    let list = div()
        .class("editor-tablist")
        .set("role", "tablist")
        .set("aria-label", "Open files")
        .on("keydown", step_focus("tab", "ArrowLeft", "ArrowRight"))
        .with((0..tabs.len()).filter_map(|at| editor_tab(app, &tabs, at, active)).collect::<Vec<_>>());
    let add = press("area-action", App::make_file)
        .flag("disabled", !can_make_a_file)
        .set("title", new_file)
        .set("aria-label", "New file")
        .with(icon(Icon::Add));
    let fill = classes("editor-fill", &[("after-active", tabs.last().copied() == Some(active))]);
    div().class("editor-tabs").with(list).with(div().class(fill).with(add))
}

const fn scope_class(kind: ScopeKind) -> &'static str {
    match kind {
        ScopeKind::Function => "ci symbol symbol-function",
        ScopeKind::Namespace => "ci symbol symbol-namespace",
        ScopeKind::Type => "ci symbol symbol-type",
    }
}

fn breadcrumbs(app: &App, active: &Tab) -> View {
    let scopes = app.editing.scopes.iter().map(|scope| {
        span()
            .class("crumb")
            .with(styled_icon(Icon::ChevronRight, "ci crumb-sep"))
            .with(styled_icon(Icon::SymbolMethod, scope_class(scope.kind)))
            .with(scope.name.clone())
    });
    nav()
        .class("breadcrumbs")
        .set("aria-label", "Breadcrumbs")
        .with(span().class("crumb").with(tab_icon(active)).with(title(app.problem(), active)))
        .with(scopes.collect::<Vec<_>>())
}

pub(super) fn editor_card(app: &App) -> View {
    let tabs = app.shown_tabs();
    div()
        .class("editor-card")
        .with(editor_tabs(app, &tabs.open, &tabs.active))
        .with(breadcrumbs(app, &tabs.active))
        .with(div().class("editor").hold(&app.editing.host))
        .with(app.dock.shows_drag.then(|| drop_zone(app)))
}
