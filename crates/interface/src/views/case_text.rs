use browser::{Event, Text};
use common::limits::LIMITS;
use problem::{CaseId, Preview, Side, Tab, lines_up_to};
use view::{Focus, Html, memo};

use super::parts::{View, press};
use super::tags::{div, label, pre, span, textarea};
use crate::App;
use crate::typing::{LastEdit, TYPED_UNITS, insert, is_drawn_whole};
use crate::words::{count, size};

const FEWEST_ROWS: usize = 2;
const MOST_ROWS: usize = 10;

#[derive(Debug, PartialEq)]
pub(super) struct Field {
    pub(super) id: CaseId,
    pub(super) side: Side,
    pub(super) label: String,
    pub(super) text: Text,
    pub(super) placeholder: Option<&'static str>,
    pub(super) last: Option<LastEdit>,
    pub(super) wants_focus: bool,
}

impl Field {
    fn focus(&self) -> Option<Focus> {
        self.wants_focus.then_some(Focus::Whole)
    }
}

fn insert_much(app: &mut App, event: &Event, id: CaseId, side: Side) {
    let typed = event.typed();
    if typed.units() > TYPED_UNITS {
        let next = insert(&event.here().value(), event.here().selection(), &typed);
        if Preview::is_needed_for(&next) {
            event.prevent();
            app.type_in_case(id, side, &next);
        }
    }
}

fn hear_typing(app: &mut App, event: &Event, id: CaseId, side: Side) {
    let typed = event.here().value();
    app.type_in_case(id, side, &typed);
    if let Some(kept) = app.problem().text(&Tab::Case(id, side)).filter(|kept| *kept != typed) {
        event.here().set_value(&kept);
    }
}

fn text_box(field: &Field) -> View {
    let (id, side) = (field.id, field.side);
    let area = textarea()
        .set("spellcheck", false)
        .set("rows", lines_up_to(&field.text, MOST_ROWS).max(FEWEST_ROWS))
        .set("placeholder", field.placeholder)
        .set("maxlength", LIMITS.case_chars)
        .value(field.text.clone())
        .focus(field.focus())
        .on("beforeinput", move |app, event| insert_much(app, event, id, side))
        .on("input", move |app, event| hear_typing(app, event, id, side))
        .on("blur", move |app, _| drop(app.edits.remove(&(id, side))));
    label().class("case-text").with(span().with(field.label.clone())).with(area)
}

fn draw_preview(field: &Field) -> View {
    let (id, side) = (field.id, field.side);
    let Preview { head, lines } = Preview::of(&field.text);
    let is_full = field.text.units() >= LIMITS.case_chars as usize;
    let more = if lines > head.len() { "\n…" } else { "" };
    let amount = format!(
        "{} {}, {}{}",
        count(lines),
        if lines == 1 { "line" } else { "lines" },
        size(field.text.units()),
        if is_full { ", the most a case can hold. Anything past that was left out." } else { "" },
    );
    let actions = div()
        .with(press("ghost", move |app| app.open_tab(Tab::Case(id, side))).focus(field.focus()).with("Open in editor"))
        .with(press("ghost", move |app| app.reset_case(id, side, &Text::default())).with("Clear"));
    let amount = span().class(is_full.then_some("full")).set("role", "status").with(amount);
    div()
        .class("case-text")
        .set("role", "group")
        .set("aria-label", field.label.clone())
        .on("keydown", move |app, event| {
            let held = event.held();
            if (held.ctrl || held.meta) && !held.shift && !held.alt && event.key().eq_ignore_ascii_case("z") {
                event.prevent();
                app.undo_paste(id, side);
            }
        })
        .with(span().with(field.label.clone()))
        .with(pre().with(format!("{}{more}", head.join("\n"))))
        .with(div().class("case-size").with(amount).with(actions))
}

pub(super) fn field(field: Field) -> Html<App> {
    let key = field.side.name();
    if is_drawn_whole(&field.text, field.last.as_ref()) {
        Html::from(text_box(&field).key(key))
    } else {
        memo(format!("preview of {key}"), field, draw_preview)
    }
}
