use browser::Event;
use problem::{Tab, is_cpp};
use view::Element;

use super::tags::{button, path, span, svg};
use crate::App;

pub(super) type View = Element<App>;

macro_rules! icons {
    ($($name:ident $glyph:literal)*) => {
        #[derive(Debug, Clone, Copy)]
        pub(super) enum Icon {
            $($name,)*
        }

        impl Icon {
            const fn glyph(self) -> &'static str {
                match self {
                    $(Self::$name => $glyph,)*
                }
            }
        }

        pub const ICONS: &str = concat!($($glyph),*);
    };
}

icons! {
    Add "\u{EA60}"
    Beaker "\u{EA79}"
    Book "\u{EAA4}"
    ChevronDown "\u{EAB4}"
    ChevronLeft "\u{EAB5}"
    ChevronRight "\u{EAB6}"
    ChevronUp "\u{EAB7}"
    ClearAll "\u{EABF}"
    Close "\u{EA76}"
    CloudDownload "\u{EAC2}"
    DebugStop "\u{EAD7}"
    DesktopDownload "\u{EA78}"
    Discard "\u{EAE2}"
    Edit "\u{EA73}"
    File "\u{EA7B}"
    Files "\u{EAF0}"
    Gear "\u{EAF8}"
    NewFile "\u{EA7F}"
    Output "\u{EB9D}"
    Play "\u{EB2C}"
    Save "\u{EB4B}"
    SymbolMethod "\u{EA8C}"
    Terminal "\u{EA85}"
    Trash "\u{EA81}"
}

pub(super) fn icon(icon: Icon) -> View {
    styled_icon(icon, "ci")
}

pub(super) fn styled_icon(icon: Icon, class: impl view::Value) -> View {
    span().class(class).set("aria-hidden", true).with(icon.glyph())
}

fn cpp_icon() -> View {
    let letter = path()
        .set("d", "M10.36 5.09A3.25 3.25 0 1 0 10.36 10.41")
        .set("fill", "none")
        .set("stroke", "#519ABA")
        .set("stroke-width", "3");
    let pluses =
        "M10 5.2h1v1.3h1.3v1h-1.3v1.3h-1v-1.3H8.7v-1H10z M13.5 6h1.1v1.4H16v1.1h-1.4v1.4h-1.1V8.5h-1.4V7.4h1.4z";
    svg()
        .class("file-icon")
        .set("viewBox", "0 0 16 16")
        .set("width", "16")
        .set("height", "16")
        .set("aria-hidden", true)
        .with(letter)
        .with(path().set("d", pluses).set("fill", "#519ABA"))
}

pub(super) fn tab_icon(tab: &Tab) -> View {
    match tab {
        Tab::Source => cpp_icon(),
        Tab::File(name) if is_cpp(name) => cpp_icon(),
        Tab::File(_) => styled_icon(Icon::File, "ci file-glyph"),
        Tab::Case(..) => styled_icon(Icon::Beaker, "ci file-glyph"),
    }
}

pub(super) fn classes(name: &str, more: &[(&str, bool)]) -> String {
    let more = more.iter().filter(|(_, is_set)| *is_set).map(|(more, _)| *more);
    [name].into_iter().chain(more).collect::<Vec<_>>().join(" ")
}

pub(super) fn press(class: &'static str, act: impl Fn(&mut App) + 'static) -> View {
    button().set("type", "button").class(class).on("click", move |app, _| act(app))
}

pub(super) fn step_focus(
    role: &'static str,
    back: &'static str,
    forward: &'static str,
) -> impl Fn(&mut App, &Event) + 'static {
    move |_, event| {
        let (items, held) = (event.here().with_role(role), event.held());
        let at = event.target().and_then(|target| items.iter().position(|item| *item == target));
        let Some(at) = at.filter(|_| !(held.ctrl || held.meta || held.alt)) else { return };
        let to = match &*event.key() {
            key if key == back => at.checked_sub(1).unwrap_or(items.len() - 1),
            key if key == forward => (at + 1) % items.len(),
            "Home" => 0,
            "End" => items.len() - 1,
            _ => return,
        };
        event.prevent();
        if let Some(item) = items.get(to) {
            item.focus();
        }
    }
}
