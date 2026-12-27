use browser::Event;
use common::files::{FIRST_INPUT, SOURCE};
use common::limits::LIMITS;
use source::Severity;
use view::{Html, Part};

use super::parts::{Icon, View, classes, icon, press, step_focus};
use super::tags::{button, div, header, section, span};
use super::{cases, files, output};
use crate::App;
use crate::dock::Drop;
use crate::layout::{Area, Edge, Panel};
use crate::terminal::Wish;

const DRAGGED_PANEL: &str = "application/x-skeletal-view";

const fn panel_icon(panel: Panel) -> Icon {
    match panel {
        Panel::Files => Icon::Files,
        Panel::Cases => Icon::Beaker,
        Panel::Output => Icon::Output,
        Panel::Terminal => Icon::Terminal,
    }
}

const fn chevron_icon(edge: Edge, is_open: bool) -> Icon {
    match (edge, is_open) {
        (Edge::Left, true) | (Edge::Right, false) => Icon::ChevronLeft,
        (Edge::Left, false) | (Edge::Right, true) => Icon::ChevronRight,
        (Edge::Bottom, true) => Icon::ChevronDown,
        (Edge::Bottom, false) => Icon::ChevronUp,
    }
}

fn drag_over(app: &mut App, event: &Event, find: impl FnOnce(&App) -> Drop) {
    if app.dock.shows_drag {
        event.allow_drop();
        event.stop();
        app.dock.drop = Some(find(app));
    }
}

fn drop_here(app: &mut App, event: &Event) {
    if app.dock.shows_drag {
        event.prevent();
        event.stop();
        app.dock.drop_here();
    }
}

fn badge(app: &App, panel: Panel) -> Option<View> {
    let compile = app.judging.run.compile.as_ref().filter(|_| panel == Panel::Output)?;
    let found = compile.diagnostics.len();
    let has_errors = compile.diagnostics.iter().any(|found| found.severity == Severity::Error);
    let (tone, what) = if has_errors { ("error", "problems") } else { ("warning", "warnings") };
    let badge = span().class(format!("panel-count {tone}")).set("aria-label", format!("{found} {what}")).with(found);
    (found > 0).then_some(badge)
}

fn tab(app: &App, edge: Edge, at: usize, is_strip: bool) -> Option<View> {
    let area = app.dock.layout.area(edge);
    let (panel, shown) = (*area.panels.get(at)?, area.shown());
    let before = at.checked_sub(1).and_then(|at| area.panels.get(at)).copied();
    let after = area.panels.get(at + 1).copied();
    let is_selected = shown == Some(panel);
    let is_beside = |other: Option<Panel>| !is_strip && !is_selected && other.is_some() && other == shown;
    let drops_at = |wanted| app.dock.drop == Some(Drop::Tab { edge, at: wanted });
    let class = classes(
        if is_strip { "strip-tab" } else { "area-tab" },
        &[
            ("before-active", is_beside(after)),
            ("after-active", is_beside(before)),
            ("separated", !is_strip && !is_selected && before.is_some() && before != shown),
            ("drop-before", drops_at(at)),
            ("drop-after", after.is_none() && drops_at(at + 1)),
            ("dragged", app.dock.shows_drag && app.dock.dragged == Some(panel)),
        ],
    );
    let title = is_strip.then_some(panel.title());
    let tab = button()
        .key(panel.id())
        .set("type", "button")
        .set("role", "tab")
        .set("id", format!("tab-{}", panel.id()))
        .class(class)
        .set("aria-selected", is_selected)
        .set("aria-controls", format!("view-{}", panel.id()))
        .set("title", title)
        .set("aria-label", title)
        .set("draggable", true)
        .on("dragstart", move |app, event| {
            event.carry(DRAGGED_PANEL, panel.id());
            app.start_drag(panel);
        })
        .on("dragend", |app, _| app.dock.let_go())
        .on("dragover", move |app, event| {
            let (place, (left, top)) = (event.here().rectangle(), event.position());
            let is_after =
                if is_strip { top > place.top + place.height / 2.0 } else { left > place.left + place.width / 2.0 };
            drag_over(app, event, |_| Drop::Tab { edge, at: at + usize::from(is_after) });
        })
        .on("drop", drop_here)
        .on("click", move |app, _| app.show_panel(panel))
        .on("contextmenu", move |app, event| {
            event.prevent();
            app.open_menu(panel, event.position());
        });
    let tab = if is_strip { tab.with(icon(panel_icon(panel))) } else { tab.with(panel.title()) };
    Some(tab.with(badge(app, panel)))
}

fn new_file(app: &App) -> View {
    let can_make_a_file = app.can_make_a_file();
    let full = format!("A problem can have at most {} files", LIMITS.max_files);
    press("area-action", App::make_file)
        .flag("disabled", !can_make_a_file)
        .set("title", if can_make_a_file { "New file".into() } else { full })
        .set("aria-label", "New file")
        .with(icon(Icon::NewFile))
}

fn new_case(app: &App) -> View {
    press("area-action", App::add_case)
        .flag("disabled", app.problem().tests.len() >= LIMITS.max_cases as usize)
        .set("title", "New test case")
        .set("aria-label", "New test case")
        .with(icon(Icon::Add))
}

fn terminal_actions(app: &App) -> Vec<View> {
    let has_first_input = app.problem().files.has(FIRST_INPUT);
    let test = if has_first_input {
        format!("Type the command that runs your program on {FIRST_INPUT}")
    } else {
        format!("Add {FIRST_INPUT} first, with + beside {SOURCE}")
    };
    vec![
        press("area-action text", |app| app.show_terminal(Wish::Compile))
            .set("title", format!("Type your g++ command ({}+Shift+B)", app.platform.modifier_key()))
            .set("aria-label", "Type your g++ command")
            .with("g++"),
        press("area-action text", |app| app.show_terminal(Wish::Test))
            .flag("disabled", !has_first_input)
            .set("title", test)
            .with(format!("Test {FIRST_INPUT}")),
        press("area-action", |app| app.terminal.clear())
            .set("title", "Clear")
            .set("aria-label", "Clear the terminal")
            .with(icon(Icon::ClearAll)),
    ]
}

fn actions(app: &App, panel: Panel) -> Vec<View> {
    match panel {
        Panel::Files => vec![new_file(app)],
        Panel::Cases => vec![new_case(app)],
        Panel::Output => Vec::new(),
        Panel::Terminal => terminal_actions(app),
    }
}

fn chevron(edge: Edge, area: &Area) -> View {
    let what = format!("{} the {}", if area.is_open { "Hide" } else { "Show" }, edge.title());
    let keys = if area.panels.contains(&Panel::Terminal) { " (Ctrl+`)" } else { "" };
    press("area-action chevron", move |app| app.dock.toggle(edge))
        .set("title", format!("{what}{keys}"))
        .set("aria-label", what)
        .set("aria-expanded", area.is_open)
        .with(icon(chevron_icon(edge, area.is_open)))
}

fn panel_view(app: &App, area: &Area, panel: Panel) -> View {
    let view = div()
        .key(panel.id())
        .set("id", format!("view-{}", panel.id()))
        .class(format!("area-view view-{}", panel.id()))
        .set("role", "tabpanel")
        .set("aria-labelledby", format!("tab-{}", panel.id()))
        .set("tabindex", (panel == Panel::Output).then_some("0"))
        .flag("hidden", area.active != Some(panel));
    match panel {
        Panel::Files => view.with(files::files(app)),
        Panel::Cases => cases::cases(app, view),
        Panel::Output => output::output(app, view),
        Panel::Terminal => view.with(div().class("terminal-wrap").hold(&app.terminal.host)),
    }
}

fn head(app: &App, edge: Edge, tabs: Vec<View>) -> View {
    let area = app.dock.layout.area(edge);
    let shown = area.shown();
    let mut more: Vec<Html<App>> = Vec::new();
    for action in shown.map_or_default(|panel| actions(app, panel)) {
        action.add_to(&mut more);
    }
    if !more.is_empty() {
        span().class("action-separator").set("role", "separator").add_to(&mut more);
    }
    let is_last_shown = shown.is_some() && area.panels.last().copied() == shown;
    header()
        .class("area-head")
        .with(
            div()
                .class("area-tabs")
                .set("role", "tablist")
                .set("aria-label", format!("{} views", edge.capital_title()))
                .on("keydown", step_focus("tab", "ArrowLeft", "ArrowRight"))
                .with(tabs),
        )
        .with(
            div().class(classes("area-fill", &[("after-active", is_last_shown)])).with(more).with(chevron(edge, area)),
        )
}

fn strip(edge: Edge, area: &Area, tabs: Vec<View>) -> View {
    let tabs = div()
        .class("strip-tabs")
        .set("role", "tablist")
        .set("aria-orientation", "vertical")
        .set("aria-label", format!("{} views", edge.capital_title()))
        .on("keydown", step_focus("tab", "ArrowUp", "ArrowDown"))
        .with(tabs);
    div().class("area-strip").with(chevron(edge, area)).with(tabs)
}

pub(super) fn area(app: &App, edge: Edge) -> View {
    let area = app.dock.layout.area(edge);
    let is_strip = edge != Edge::Bottom && !area.is_open;
    let is_single = edge != Edge::Bottom && area.is_open && area.panels.len() == 1;
    let tabs: Vec<_> = (0..area.panels.len()).filter_map(|at| tab(app, edge, at, is_strip)).collect();
    let is_over_body = matches!(app.dock.drop, Some(Drop::Body { edge: over, .. }) if over == edge);
    let end = move |app: &App| app.dock.layout.area(edge).panels.len();
    let body = div()
        .class("area-body")
        .flag("hidden", !area.is_open)
        .on("dragover", move |app, event| drag_over(app, event, |app| Drop::Body { edge, at: end(app) }))
        .on("drop", drop_here)
        .with(area.panels.iter().map(|&panel| panel_view(app, area, panel)).collect::<Vec<_>>())
        .with(app.dock.shows_drag.then(|| div().class(classes("drop-overlay", &[("active", is_over_body)]))));
    let class = classes(
        &format!("area area-{}", edge.id()),
        &[
            ("collapsed", !area.is_open),
            ("folded", is_strip),
            ("single", is_single),
            ("drop-target", app.dock.drop.and_then(Drop::area) == Some(edge)),
        ],
    );
    section()
        .key(format!("area-{}", edge.id()))
        .class(class)
        .set("aria-label", edge.capital_title())
        .set("data-area", edge.id())
        .on("dragover", move |app, event| drag_over(app, event, |app| Drop::Tab { edge, at: end(app) }))
        .on("drop", drop_here)
        .with(if is_strip { strip(edge, area, tabs) } else { head(app, edge, tabs) })
        .with(body)
}
