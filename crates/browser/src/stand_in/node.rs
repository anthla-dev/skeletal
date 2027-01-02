use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fmt::{self, Debug, Formatter, Write};
use std::iter::successors;
use std::rc::{Rc, Weak};

use super::event::{Details, Listeners};
use super::spawn;
use super::text::Text;
use crate::Rectangle;

#[derive(Default)]
struct Inside {
    tag: String,
    text: RefCell<String>,
    attributes: RefCell<BTreeMap<String, String>>,
    value: RefCell<Text>,
    is_checked: Cell<bool>,
    selection: Cell<(usize, usize)>,
    rectangle: Cell<Rectangle>,
    parent: RefCell<Weak<Self>>,
    children: RefCell<Vec<Node>>,
    listeners: Listeners,
    focused_before: RefCell<Option<Node>>,
}

#[derive(Clone)]
pub struct Node(Rc<Inside>);

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Node {}

impl Debug for Node {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        if self.0.tag.is_empty() {
            return formatter.write_str(&self.0.text.borrow());
        }
        write!(formatter, "<{}", self.0.tag)?;
        for (name, value) in &*self.0.attributes.borrow() {
            write!(formatter, " {name}={value:?}")?;
        }
        if !self.0.value.borrow().is_empty() {
            write!(formatter, " .value={:?}", self.0.value.borrow())?;
        }
        if self.is_checked() {
            formatter.write_str(" .checked")?;
        }
        formatter.write_char('>')?;
        self.children().iter().try_for_each(|child| write!(formatter, "{child:?}"))?;
        write!(formatter, "</{}>", self.0.tag)
    }
}

thread_local! {
    static BODY: Node = Node::element("body");
    static FOCUSED: RefCell<Option<Node>> = const { RefCell::new(None) };
    static REVEALED: RefCell<Option<Node>> = const { RefCell::new(None) };
}

pub fn body() -> Node {
    BODY.with(Node::clone)
}

pub fn focused() -> Option<Node> {
    FOCUSED.with_borrow(Clone::clone)
}

pub fn has_focus() -> bool {
    focused().is_some()
}

pub fn last_revealed() -> Option<Node> {
    REVEALED.with_borrow(Clone::clone)
}

pub(super) fn move_focus(to: Option<Node>) {
    let from = FOCUSED.with_borrow_mut(|focused| std::mem::replace(focused, to.clone()));
    for (node, names) in [(from, ["blur", "focusout"]), (to, ["focus", "focusin"])] {
        for name in names {
            if let Some(node) = &node {
                node.happens(name, Details::default());
            }
        }
    }
}

impl Node {
    pub fn element(tag: &str) -> Self {
        Self(Rc::new(Inside { tag: tag.into(), ..Inside::default() }))
    }

    pub fn text(text: &str) -> Self {
        Self(Rc::new(Inside { text: RefCell::new(text.into()), ..Inside::default() }))
    }

    pub fn write(&self, text: &str) {
        self.0.text.replace(text.into());
    }

    pub fn parent(&self) -> Option<Self> {
        self.0.parent.borrow().upgrade().map(Self)
    }

    pub fn insert(&self, child: &Self, before: Option<&Self>) {
        assert!(!child.contains(self), "a node can't hold itself");
        child.remove();
        let mut children = self.0.children.borrow_mut();
        let next = |before| children.iter().position(|child| child == before);
        let at = before.map_or(Some(children.len()), next);
        assert!(at.is_some(), "a node can only go before one that is there");
        children.insert(at.unwrap_or_default(), child.clone());
        child.0.parent.replace(Rc::downgrade(&self.0));
    }

    pub fn remove(&self) {
        let Some(parent) = self.parent() else { return };
        if focused().is_some_and(|focused| self.contains(&focused)) {
            move_focus(None);
        }
        parent.0.children.borrow_mut().retain(|child| child != self);
        self.0.parent.take();
    }

    pub fn contains(&self, other: &Self) -> bool {
        other.way_up().any(|node| node == *self)
    }

    pub fn set(&self, name: &str, value: &str) {
        self.0.attributes.borrow_mut().insert(name.into(), value.into());
    }

    pub fn unset(&self, name: &str) {
        self.0.attributes.borrow_mut().remove(name);
    }

    pub fn value(&self) -> Text {
        self.0.value.borrow().clone()
    }

    pub fn set_value(&self, value: &Text) {
        self.0.value.replace(value.clone());
        self.0.selection.set((value.units(), value.units()));
    }

    pub fn is_checked(&self) -> bool {
        self.0.is_checked.get()
    }

    pub fn check(&self, is_checked: bool) {
        self.0.is_checked.set(is_checked);
    }

    pub fn open(&self) {
        assert!(self.is_on_the_page(), "only a dialog on the page can open");
        self.set("open", "");
        self.0.focused_before.replace(focused());
        if let Some(first) = self.all().into_iter().find(Self::can_hold_focus) {
            first.focus();
        }
    }

    pub fn close(&self) {
        if self.attribute("open").is_none() {
            return;
        }
        self.unset("open");
        if let Some(before) = self.0.focused_before.take().filter(Self::can_hold_focus) {
            before.focus();
        }
        let closed = self.clone();
        spawn(async move {
            closed.happens("close", Details::default());
        });
    }

    pub fn focus(&self) {
        if self.is_on_the_page() && focused().as_ref() != Some(self) {
            move_focus(Some(self.clone()));
        }
    }

    pub fn select(&self, start: usize, end: usize) {
        self.0.selection.set((start, end));
    }

    pub fn selection(&self) -> (usize, usize) {
        self.0.selection.get()
    }

    pub fn reveal(&self) {
        REVEALED.replace(Some(self.clone()));
    }

    pub fn rectangle(&self) -> Rectangle {
        self.0.rectangle.get()
    }

    pub fn place(&self, rectangle: Rectangle) {
        self.0.rectangle.set(rectangle);
    }

    pub fn with_role(&self, role: &str) -> Vec<Self> {
        self.all().into_iter().filter(|node| node.attribute("role").as_deref() == Some(role)).collect()
    }

    pub(super) fn listeners(&self) -> &Listeners {
        &self.0.listeners
    }

    pub fn tag(&self) -> &str {
        &self.0.tag
    }

    pub fn attribute(&self, name: &str) -> Option<String> {
        self.0.attributes.borrow().get(name).cloned()
    }

    pub fn children(&self) -> Vec<Self> {
        self.0.children.borrow().clone()
    }

    pub fn all(&self) -> Vec<Self> {
        let below = self.children().into_iter().flat_map(|child| child.all());
        std::iter::once(self.clone()).chain(below).collect()
    }

    pub fn way_up(&self) -> impl Iterator<Item = Self> + use<> {
        successors(Some(self.clone()), Self::parent)
    }

    pub fn is_on_the_page(&self) -> bool {
        body().contains(self)
    }

    pub fn written(&self) -> String {
        if self.0.tag.is_empty() {
            return self.0.text.borrow().clone();
        }
        self.children().iter().map(Self::written).collect()
    }
}
