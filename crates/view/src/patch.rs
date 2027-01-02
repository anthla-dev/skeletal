use std::cell::{Cell, RefCell};
use std::mem;
use std::rc::{Rc, Weak};

use browser::{Event, Listener, Node, listen_to_page};

use crate::html::{Attribute, Element, Field, Focus, Handler, Html, Inputs, Listening, Parts, Place, Written};
use crate::page::{App, Page};

struct Heard<A> {
    place: Place,
    name: &'static str,
    act: Rc<RefCell<Handler<A>>>,
    _listener: Listener,
}

struct Drawn<A> {
    tag: &'static str,
    key: Option<Written>,
    inputs: Option<Inputs>,
    attributes: Vec<Attribute>,
    listeners: Vec<Heard<A>>,
    children: Vec<Shown<A>>,
    held: Option<Node>,
    field: Option<Field>,
    is_field_used: Rc<Cell<bool>>,
    is_open: bool,
}

enum Kind<A> {
    Text(Written),
    Element(Box<Drawn<A>>),
}

pub(crate) struct Shown<A> {
    node: Node,
    kind: Kind<A>,
}

impl<A> Shown<A> {
    fn key(&self) -> Option<&Written> {
        match &self.kind {
            Kind::Text(_) => None,
            Kind::Element(drawn) => drawn.key.as_ref(),
        }
    }

    fn has_inputs(&self, inputs: &Inputs) -> bool {
        matches!(&self.kind, Kind::Element(drawn) if drawn.inputs.as_ref() == Some(inputs))
    }
}

enum Plain<A> {
    Text(Written),
    Element(Element<A>, Option<Inputs>),
}

impl<A> From<Html<A>> for Plain<A> {
    fn from(html: Html<A>) -> Self {
        match html {
            Html::Text(text) => Self::Text(text),
            Html::Element(element) => Self::Element(element, None),
            Html::Memo(memo) => Self::Element((memo.draw)().key(memo.key), Some(memo.inputs)),
        }
    }
}

fn patch_attributes(node: &Node, known: &[Attribute], next: &[Attribute]) {
    for (at, (name, value)) in next.iter().enumerate() {
        let here = known.get(at).filter(|(known, _)| known == name);
        let before = here.or_else(|| known.iter().find(|(known, _)| known == name));
        if before.is_none_or(|(_, before)| before != value) {
            node.set(name, value);
        }
    }
    for (name, _) in known {
        if !next.iter().any(|(kept, _)| kept == name) {
            node.unset(name);
        }
    }
}

fn patch_field(node: &Node, known: Option<&Field>, next: Option<&Field>, is_used: bool) {
    if known == next && !is_used {
        return;
    }
    match next {
        Some(Field::Text(value)) if node.value() != *value => node.set_value(value),
        Some(Field::Switch(is_on)) if node.is_checked() != *is_on => node.check(*is_on),
        _ => {}
    }
}

fn swap_held(node: &Node, known: Option<&Node>, next: Option<&Node>) {
    if known != next
        && let Some(gone) = known.filter(|gone| gone.parent().as_ref() == Some(node))
    {
        gone.remove();
    }
    if let Some(held) = next.filter(|held| held.parent().as_ref() != Some(node)) {
        node.insert(held, None);
    }
}

pub(crate) struct Patcher<A: App> {
    page: Weak<Page<A>>,
    dialogs: Vec<(Node, bool)>,
    focus: Option<(Node, Focus)>,
    revealed: Option<Node>,
}

impl<A: App> Patcher<A> {
    pub(crate) fn new(page: Weak<Page<A>>) -> Self {
        Self { page, dialogs: Vec::new(), focus: None, revealed: None }
    }

    pub(crate) fn finish(self) {
        for (dialog, is_open) in self.dialogs {
            if is_open {
                dialog.open();
            } else {
                dialog.close();
            }
        }
        if let Some((node, focus)) = self.focus {
            node.focus();
            if let Focus::Selecting(units) = focus {
                node.select(0, units);
            }
        }
        if let Some(node) = self.revealed {
            node.reveal();
        }
    }

    fn make(&mut self, plain: Plain<A>) -> Shown<A> {
        match plain {
            Plain::Text(text) => Shown { node: Node::text(&text), kind: Kind::Text(text) },
            Plain::Element(Element(element), inputs) => {
                let node = Node::element(element.tag);
                let mut drawn = Drawn {
                    tag: element.tag,
                    key: element.key.clone(),
                    inputs,
                    attributes: Vec::new(),
                    listeners: Vec::new(),
                    children: Vec::new(),
                    held: None,
                    field: None,
                    is_field_used: Rc::default(),
                    is_open: false,
                };
                self.patch_element(&node, &mut drawn, *element);
                Shown { node, kind: Kind::Element(Box::new(drawn)) }
            }
        }
    }

    fn patch(&mut self, parent: &Node, shown: &mut Shown<A>, html: Html<A>) {
        if matches!(&html, Html::Memo(memo) if shown.has_inputs(&memo.inputs)) {
            return;
        }
        match (&mut shown.kind, html.into()) {
            (Kind::Text(known), Plain::Text(text)) => {
                if *known != text {
                    shown.node.write(&text);
                    *known = text;
                }
            }
            (Kind::Element(drawn), Plain::Element(Element(element), inputs)) if drawn.tag == element.tag => {
                drawn.inputs = inputs;
                self.patch_element(&shown.node, drawn, *element);
            }
            (_, plain) => {
                let made = self.make(plain);
                parent.insert(&made.node, Some(&shown.node));
                mem::replace(shown, made).node.remove();
            }
        }
    }

    fn patch_element(&mut self, node: &Node, drawn: &mut Drawn<A>, element: Parts<A>) {
        patch_attributes(node, &drawn.attributes, &element.attributes);
        drawn.attributes = element.attributes;
        self.patch_listeners(node, drawn, element.listeners);
        self.patch_children(node, &mut drawn.children, element.children);
        swap_held(node, drawn.held.as_ref(), element.held.as_ref());
        drawn.held = element.held;
        patch_field(node, drawn.field.as_ref(), element.field.as_ref(), drawn.is_field_used.take());
        drawn.field = element.field;
        if drawn.is_open != element.is_open {
            drawn.is_open = element.is_open;
            self.dialogs.push((node.clone(), element.is_open));
        }
        if let Some(focus) = element.focus {
            self.focus = Some((node.clone(), focus));
        }
        if element.is_revealed {
            self.revealed = Some(node.clone());
        }
    }

    fn patch_listeners(&self, node: &Node, drawn: &mut Drawn<A>, next: Vec<Listening<A>>) {
        let heard = &mut drawn.listeners;
        heard.retain(|known| next.iter().any(|next| (next.place, next.name) == (known.place, known.name)));
        for next in next {
            match heard.iter().find(|known| (next.place, next.name) == (known.place, known.name)) {
                Some(known) => drop(known.act.replace(next.act)),
                None => heard.push(self.listen(node, next, &drawn.is_field_used)),
            }
        }
    }

    fn listen(&self, node: &Node, next: Listening<A>, is_field_used: &Rc<Cell<bool>>) -> Heard<A> {
        let Listening { place, name, act } = next;
        let act = Rc::new(RefCell::new(act));
        let (page, current) = (Weak::clone(&self.page), Rc::clone(&act));
        let used = matches!(name, "input" | "change").then(|| Rc::clone(is_field_used));
        let hear = move |event: Event| {
            if let Some(used) = &used {
                used.set(true);
            }
            if let Some(page) = page.upgrade() {
                let act = Rc::clone(&*current.borrow());
                page.hear(act, event);
            }
        };
        let listener = match place {
            Place::Here => node.listen(name, hear),
            Place::Page { is_first } => listen_to_page(name, is_first, hear),
        };
        Heard { place, name, act, _listener: listener }
    }

    pub(crate) fn patch_children(&mut self, parent: &Node, shown: &mut Vec<Shown<A>>, next: Vec<Html<A>>) {
        let mut pairs = shown.iter().zip(&next);
        if shown.len() != next.len() || pairs.any(|(shown, next)| shown.key() != next.key()) {
            shown.retain(|known| {
                let stays = known.key().is_none_or(|key| next.iter().any(|next| next.key() == Some(key)));
                if !stays {
                    known.node.remove();
                }
                stays
            });
        }
        let count = next.len();
        for (at, html) in next.into_iter().enumerate() {
            if let Some(known) = shown.get_mut(at).filter(|known| known.key() == html.key()) {
                self.patch(parent, known, html);
                continue;
            }
            let key = html.key();
            let from = key.and_then(|key| shown.iter().skip(at).position(|known| known.key() == Some(key)));
            let here = match from {
                Some(ahead) => {
                    let mut known = shown.remove(at + ahead);
                    self.patch(parent, &mut known, html);
                    known
                }
                None => self.make(html.into()),
            };
            parent.insert(&here.node, shown.get(at).map(|next| &next.node));
            shown.insert(at, here);
        }
        for gone in shown.drain(count..) {
            gone.node.remove();
        }
    }
}
