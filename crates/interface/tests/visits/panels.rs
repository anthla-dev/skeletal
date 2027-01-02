use browser::Rectangle;
use browser::stand_in::{Details, Node, advance, body, focused, press, resize, settle};

use crate::visit::{Visit, hit, with_class};

const START: [&str; 4] = ["left Explorer", "*bottom Output", "bottom Terminal", "*right Test cases"];

fn at(left: f64, top: f64) -> Details {
    Details { position: (left, top), ..Details::default() }
}

fn drag(visit: &Visit, panel: &str) -> Node {
    let tab = visit.find("tab", panel);
    tab.happens("dragstart", Details::default());
    advance(0.0);
    tab
}

fn square() -> Rectangle {
    Rectangle { left: 0.0, top: 0.0, width: 100.0, height: 100.0 }
}

#[test]
fn a_visit_starts_with_the_terminal_and_each_other_panel_shows_once_it_is_turned_on() {
    let visit = Visit::start();
    assert_eq!(visit.panels(), ["*bottom Terminal"]);
    visit.turn("Explorer…");
    assert_eq!(visit.panels(), ["*left Explorer", "*bottom Terminal"]);
    visit.turn("Test cases…");
    visit.turn("Output…");
    assert_eq!(visit.panels(), ["*left Explorer", "bottom Terminal", "*bottom Output", "*right Test cases"]);
    visit.reset_layout();
    assert_eq!(visit.panels(), ["left Explorer", "bottom Output", "*bottom Terminal", "*right Test cases"]);
}

#[test]
fn reset_layout_keeps_the_panels_and_reset_to_defaults_keeps_only_the_terminal() {
    let visit = Visit::with_every_panel();
    visit.turn("Test cases…");
    visit.open_menu("Output").find("menuitem", "Move to the left side bar").click();
    assert_eq!(visit.panels(), ["left Explorer", "*left Output", "*bottom Terminal"]);
    visit.reset_layout();
    assert_eq!(visit.panels(), ["left Explorer", "bottom Output", "*bottom Terminal"]);
    visit.press("Settings");
    visit.press("Reset to defaults: the panels and their layout");
    visit.press("Done");
    assert_eq!(visit.panels(), ["*bottom Terminal"]);
}

#[test]
fn an_arrow_folds_an_area_and_a_tab_opens_it() {
    let visit = Visit::with_every_panel();
    visit.press("Hide the bottom panel");
    assert_eq!(visit.panels(), ["left Explorer", "bottom Output", "bottom Terminal", "*right Test cases"]);
    visit.find("tab", "Output").click();
    assert_eq!(visit.panels(), START);
    visit.press("Show the left side bar");
    assert!(visit.find("region", "Left side bar").has("tree", "Files"));
}

#[test]
fn a_menu_opens_with_the_keyboard_in_it_and_closes_on_escape_or_a_click_elsewhere() {
    let visit = Visit::with_every_panel();
    let menu = visit.open_menu("Test cases");
    let items: Vec<_> = menu.with_role("menuitem").iter().map(Node::name).collect();
    assert_eq!(items, ["Move to the left side bar", "Move to the bottom panel", "Reset layout"]);
    assert_eq!(focused(), Some(menu.find("menuitem", "Move to the left side bar")));
    press("ArrowUp");
    assert_eq!(focused(), Some(menu.find("menuitem", "Reset layout")));
    press("Escape");
    assert!(!visit.has("menu", "Test cases view"));
    visit.open_menu("Test cases");
    visit.find("heading", "Not run yet").click();
    assert!(!visit.has("menu", "Test cases view"));
    let corner = visit.find("tab", "Test cases");
    corner.happens("contextmenu", at(1430.0, 890.0));
    let style = visit.find("menu", "Test cases view").attribute("style");
    assert_eq!(style.as_deref(), Some("left: 1200px; top: 750px"), "it stays inside the window");
}

#[test]
fn a_panel_can_be_dragged_beside_another_one() {
    let visit = Visit::with_every_panel();
    let dragged = drag(&visit, "Test cases");
    let output = visit.find("tab", "Output");
    output.place(square());
    output.happens("dragover", at(80.0, 0.0));
    assert!(
        output.attribute("class").unwrap().contains("separated")
            || !with_class(&visit, "drop-before").is_empty()
            || !with_class(&visit, "drop-after").is_empty()
    );
    output.happens("drop", Details::default());
    dragged.happens("dragend", Details::default());
    assert_eq!(visit.panels(), ["left Explorer", "bottom Output", "*bottom Test cases", "bottom Terminal"]);
    assert!(!visit.has("region", "Right side bar"), "an area without panels is gone");
}

#[test]
fn a_panel_can_be_dropped_near_an_edge_of_the_editor() {
    let visit = Visit::with_every_panel();
    drag(&visit, "Terminal");
    let editor = with_class(&visit, "edge-overlay").remove(0);
    editor.place(square());
    editor.happens("dragover", at(50.0, 40.0));
    assert_eq!(with_class(&visit, "edge-zone"), [], "the middle is near no edge");
    editor.happens("dragover", at(95.0, 50.0));
    assert_eq!(with_class(&visit, "edge-zone")[0].written(), "Move to the right side bar");
    editor.happens("drop", Details::default());
    assert_eq!(visit.panels(), ["left Explorer", "*bottom Output", "right Test cases", "*right Terminal"]);
    assert_eq!(with_class(&visit, "edge-overlay"), []);
}

#[test]
fn a_drag_that_ends_nowhere_changes_nothing() {
    let visit = Visit::with_every_panel();
    let before = visit.panels();
    let dragged = drag(&visit, "Output");
    assert_eq!(with_class(&visit, "dragging").len(), 1);
    dragged.happens("dragend", Details::default());
    assert_eq!((visit.panels(), with_class(&visit, "dragging").len()), (before, 0));
}

#[test]
fn a_border_moves_with_the_pointer_and_with_the_keyboard() {
    let visit = Visit::with_every_panel();
    let border = visit.find("separator", "Resize the right side bar");
    let width = || border.attribute("aria-valuenow").unwrap();
    assert_eq!(width(), "605");
    border.happens("pointerdown", at(800.0, 100.0));
    settle();
    body().happens("pointermove", at(760.0, 100.0));
    assert_eq!(width(), "645");
    body().happens("pointerup", Details::default());
    body().happens("pointermove", at(500.0, 100.0));
    assert_eq!(width(), "645", "it was let go");
    border.focus();
    assert!(press("ArrowRight"));
    assert_eq!(width(), "625");
    press("Home");
    assert_eq!(width(), "220");
    assert!(!press("ArrowUp"));
    resize(900.0, 600.0);
    press("End");
    assert_eq!(width(), "520", "the editor keeps its room in a smaller window");
}

#[test]
fn control_and_backtick_show_and_hide_the_terminal() {
    let visit = Visit::with_every_panel();
    hit("Ctrl+`");
    assert_eq!(visit.panels(), ["left Explorer", "bottom Output", "bottom Terminal", "*right Test cases"]);
    assert!(browser::stand_in::main_editor().has_focus());
    hit("Ctrl+`");
    assert!(browser::stand_in::screen().has_focus());
    visit.turn("Terminal…");
    assert!(!hit("Ctrl+`"), "without a terminal the key is free");
}
