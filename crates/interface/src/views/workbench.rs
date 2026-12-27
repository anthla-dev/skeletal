use browser::Event;

use super::area::area;
use super::editor::editor_card;
use super::parts::{View, classes, press, step_focus};
use super::tags::{div, main};
use crate::App;
use crate::app::Wanted;
use crate::dock::Menu;
use crate::layout::{Edge, Range};

const MENU_WIDTH: f64 = 240.0;
const MENU_HEIGHT: f64 = 150.0;

fn sash(edge: Edge, Range { size, least, most }: Range) -> View {
    let is_level = edge == Edge::Bottom;
    div()
        .key(format!("sash-{}", edge.id()))
        .class(format!("sash sash-{}", edge.id()))
        .set("role", "separator")
        .set("tabindex", "0")
        .set("aria-orientation", if is_level { "horizontal" } else { "vertical" })
        .set("aria-label", format!("Resize the {}", edge.title()))
        .set("aria-valuenow", size.to_string())
        .set("aria-valuemin", least.to_string())
        .set("aria-valuemax", most.to_string())
        .set("aria-valuetext", format!("{size} pixels"))
        .on("keydown", move |app, event| {
            let held = event.held();
            if !(held.ctrl || held.meta || held.alt) && app.dock.resize_with_key(edge, &event.key()) {
                event.prevent();
            }
        })
        .on("pointerdown", move |app, event| {
            if event.button() == 0 {
                event.prevent();
                app.dock.start_resizing(edge, event.position());
            }
        })
}

fn dismiss(app: &mut App, event: &Event) {
    let menus = event.here().with_role("menu");
    let is_inside = event.target().is_some_and(|target| menus.iter().any(|menu| menu.contains(&target)));
    if !is_inside {
        app.dock.menu = None;
    }
}

fn menu(app: &App, menu: Menu) -> View {
    let Menu { panel, position: (left, top) } = menu;
    let (width, height) = app.dock.window;
    let elsewhere = Edge::ALL.into_iter().filter(|&edge| edge != app.dock.layout.edge_of(panel));
    let moves = elsewhere.enumerate().map(|(at, edge)| {
        press("", move |app| app.dock.move_panel(panel, edge))
            .set("role", "menuitem")
            .focus(app.wants(&Wanted::Menu).filter(|_| at == 0))
            .with(format!("Move to the {}", edge.title()))
    });
    div()
        .class("context-menu")
        .set("role", "menu")
        .set("aria-label", format!("{} view", panel.title()))
        .set("style", format!("left: {}px; top: {}px", left.min(width - MENU_WIDTH), top.min(height - MENU_HEIGHT)))
        .on("keydown", step_focus("menuitem", "ArrowUp", "ArrowDown"))
        .on_page_first("pointerdown", dismiss)
        .on_page_first("keydown", |app, event| {
            if event.key() == "Escape" {
                app.dock.menu = None;
            }
        })
        .on_page("blur", |app, _| app.dock.menu = None)
        .with(moves.collect::<Vec<_>>())
        .with(div().class("menu-separator").set("role", "separator"))
        .with(press("", |app| app.dock.reset_layout()).set("role", "menuitem").with("Reset layout"))
}

pub(super) fn workbench(app: &App) -> View {
    let (dock, measures) = (&app.dock, app.dock.measures());
    let area = |edge| (!dock.layout.area(edge).panels.is_empty()).then(|| area(app, edge));
    let sash = |edge| dock.layout.area(edge).shown().map(|_| sash(edge, measures.range(edge)));
    let center = div()
        .class("center")
        .set("style", measures.rows())
        .with(editor_card(app))
        .with(sash(Edge::Bottom))
        .with(area(Edge::Bottom));
    let mut workbench =
        main().class(classes("workbench", &[("dragging", dock.shows_drag)])).set("style", measures.columns());
    if dock.resizing.is_some() {
        workbench = workbench
            .on_page("pointermove", |app, event| app.dock.resize(event.position()))
            .on_page("pointerup", |app, _| app.dock.resizing = None);
    }
    if dock.shows_drag {
        workbench = workbench.on_page("dragover", |app, _| app.dock.drop = None);
    }
    workbench
        .with(area(Edge::Left))
        .with(sash(Edge::Left))
        .with(center)
        .with(sash(Edge::Right))
        .with(area(Edge::Right))
        .with(dock.menu.map(|shown| menu(app, shown)))
}
