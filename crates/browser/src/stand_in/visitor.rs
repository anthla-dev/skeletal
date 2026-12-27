use super::event::Details;
use super::node::{Node, body, focused};
use super::text::Text;
use crate::Held;

const CAN_HOLD_FOCUS: [&str; 5] = ["button", "input", "select", "summary", "textarea"];
const NAMED_BY_CONTENTS: [&str; 8] = ["button", "cell", "heading", "link", "menuitem", "option", "tab", "treeitem"];

impl Node {
    pub fn is_drawn(&self) -> bool {
        self.way_up().all(|node| {
            let is_closed = node.tag() == "dialog" && node.attribute("open").is_none();
            let is_folded = node.parent().is_some_and(|parent| {
                parent.tag() == "details" && parent.attribute("open").is_none() && node.tag() != "summary"
            });
            !is_closed && !is_folded && node.attribute("hidden").is_none()
        })
    }

    pub(super) fn can_hold_focus(&self) -> bool {
        let could = CAN_HOLD_FOCUS.contains(&self.tag())
            || self.attribute("tabindex").is_some()
            || (self.tag() == "a" && self.attribute("href").is_some());
        could && self.attribute("disabled").is_none() && self.is_drawn()
    }

    pub fn role(&self) -> String {
        if let Some(role) = self.attribute("role") {
            return role;
        }
        let kind = self.attribute("type");
        let role = match (self.tag(), kind.as_deref()) {
            ("a", _) if self.attribute("href").is_some() => "link",
            ("h1" | "h2" | "h3", _) => "heading",
            ("input", Some(kind @ ("checkbox" | "radio"))) => kind,
            ("input", Some("number")) => "spinbutton",
            ("input" | "textarea", _) => "textbox",
            ("li", _) => "listitem",
            ("nav", _) => "navigation",
            ("section", _) if self.attribute("aria-label").is_some() => "region",
            ("select", _) => "combobox",
            ("td", _) => "cell",
            ("ul", _) => "list",
            (tag, _) => tag,
        };
        role.into()
    }

    fn label(&self) -> Option<Self> {
        let id = self.attribute("id");
        let names = |label: &Self| label.tag() == "label" && id.is_some() && label.attribute("for") == id;
        self.way_up().find(|node| node.tag() == "label").or_else(|| body().all().into_iter().find(names))
    }

    fn said(&self) -> String {
        if self.attribute("aria-hidden").as_deref() == Some("true") || self.tag() == "textarea" {
            return String::new();
        }
        if self.tag().is_empty() {
            return self.written();
        }
        self.children().iter().map(Self::said).collect()
    }

    pub fn name(&self) -> String {
        let labelled_by = self.attribute("aria-labelledby");
        let named =
            labelled_by.and_then(|id| body().all().into_iter().find(|node| node.attribute("id").as_ref() == Some(&id)));
        let contents = || NAMED_BY_CONTENTS.contains(&&*self.role()).then(|| self.said());
        let is_control = matches!(self.tag(), "input" | "select" | "textarea");
        let label = || self.label().filter(|_| is_control).map(|label| label.said());
        let name = self.attribute("aria-label").or_else(|| named.map(|node| node.said()));
        let name = name.or_else(label).or_else(contents).filter(|name| !name.trim().is_empty());
        let name = name.or_else(|| self.attribute("title")).unwrap_or_default();
        name.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    pub fn find_all(&self, role: &str, name: &str) -> Vec<Self> {
        let is_called = |called: &str| name.strip_suffix('…').map_or(called == name, |start| called.starts_with(start));
        let is_it = |node: &Self| node.is_drawn() && node.role() == role && is_called(&node.name());
        self.all().into_iter().filter(|node| !node.tag().is_empty() && is_it(node)).collect()
    }

    pub fn has(&self, role: &str, name: &str) -> bool {
        !self.find_all(role, name).is_empty()
    }

    pub fn find(&self, role: &str, name: &str) -> Self {
        let mut found = self.find_all(role, name);
        let known = || self.find_all(role, "…").iter().map(Self::name).collect::<Vec<_>>();
        assert_eq!(found.len(), 1, "looking for the {role} {name:?} among {:?}", known());
        found.remove(0)
    }

    fn does(&self, name: &str) -> bool {
        self.happens(name, Details::default())
    }

    pub fn click(&self) {
        assert!(self.is_drawn(), "nobody can click what isn't drawn: {self:?}");
        if self.way_up().any(|node| node.attribute("disabled").is_some()) {
            return;
        }
        self.does("pointerdown");
        if !self.does("mousedown") {
            match self.way_up().find(Self::can_hold_focus) {
                Some(node) => node.focus(),
                None => super::node::move_focus(None),
            }
        }
        self.does("pointerup");
        self.clicked();
    }

    fn clicked(&self) {
        let (kind, was_checked) = (self.attribute("type").unwrap_or_default(), self.is_checked());
        let is_switch = self.tag() == "input" && matches!(&*kind, "checkbox" | "radio");
        if is_switch {
            self.check(kind == "radio" || !was_checked);
        }
        let is_prevented = self.does("click");
        if is_switch && is_prevented {
            self.check(was_checked);
        } else if is_switch && self.is_checked() != was_checked {
            self.does("input");
            self.does("change");
        } else if let Some(details) = self.parent().filter(|_| self.tag() == "summary" && !is_prevented) {
            match details.attribute("open") {
                Some(_) => details.unset("open"),
                None => details.set("open", ""),
            }
        }
    }

    pub fn fill(&self, text: &str) {
        self.focus();
        self.set_value(&Text::from(text));
        self.does("input");
    }

    pub fn choose(&self, value: &str) {
        self.focus();
        self.set_value(&Text::from(value));
        self.does("input");
        self.does("change");
    }

    pub fn paste(&self, text: &str) {
        self.focus();
        let pasted = Details { pasted: Text::from(text), ..Details::default() };
        let typed = Details { typed: Text::from(text), ..Details::default() };
        if self.happens("paste", pasted) || self.happens("beforeinput", typed) {
            return;
        }
        let ((start, end), value) = (self.selection(), self.value());
        let after = value.after_units(end);
        self.set_value(&value.first_units(start).join(&text.into()).join(&after));
        self.does("input");
    }
}

pub fn press(keys: &str) -> bool {
    let (held, key) = keys.rsplit_once('+').map_or(("", keys), |(held, key)| (held, key));
    let holds = |name: &str| held.split('+').any(|held| held == name);
    let code = match key {
        "`" => "Backquote".into(),
        key if key.len() == 1 => format!("Key{}", key.to_uppercase()),
        key => key.into(),
    };
    let details = Details {
        key: key.into(),
        code,
        held: Held { ctrl: holds("Ctrl"), meta: holds("Meta"), alt: holds("Alt"), shift: holds("Shift") },
        ..Details::default()
    };
    let here = focused().unwrap_or_else(body);
    if here.happens("keydown", details) {
        return true;
    }
    match key {
        "Enter" | " " if held.is_empty() && here.tag() == "button" => here.clicked(),
        "Escape" => {
            let is_open = |node: &Node| node.tag() == "dialog" && node.attribute("open").is_some();
            if let Some(dialog) = body().all().into_iter().rfind(is_open) {
                dialog.close();
            }
        }
        _ => {}
    }
    false
}
