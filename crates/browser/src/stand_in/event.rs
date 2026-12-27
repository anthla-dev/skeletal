use std::cell::{Cell, RefCell};
use std::fmt::{self, Debug, Formatter};
use std::rc::Rc;

use super::node::{Node, body};
use super::text::Text;
use crate::Held;

const STAYS: [&str; 3] = ["blur", "close", "focus"];

type Act = Rc<dyn Fn(Event)>;

struct Heard {
    name: &'static str,
    is_first: bool,
    act: Act,
    is_on: Cell<bool>,
}

#[derive(Default)]
pub(super) struct Listeners(RefCell<Vec<Rc<Heard>>>);

impl Listeners {
    fn add(&self, name: &'static str, is_first: bool, act: impl Fn(Event) + 'static) -> Rc<Heard> {
        let heard = Rc::new(Heard { name, is_first, act: Rc::new(act), is_on: Cell::new(true) });
        self.0.borrow_mut().retain(|heard| heard.is_on.get());
        self.0.borrow_mut().push(Rc::clone(&heard));
        heard
    }

    fn tell(&self, is_first: bool, name: &str, here: &Node, happening: &Rc<Happening>) {
        let known = self.0.borrow().clone();
        for heard in known.iter().filter(|heard| heard.name == name && heard.is_first == is_first) {
            if heard.is_on.get() {
                (heard.act)(Event { happening: Rc::clone(happening), here: here.clone() });
            }
        }
    }
}

thread_local! {
    static PAGE: Listeners = Listeners::default();
}

#[derive(Debug, Clone, Default)]
pub struct Details {
    pub key: String,
    pub code: String,
    pub held: Held,
    pub button: i32,
    pub position: (f64, f64),
    pub typed: Text,
    pub pasted: Text,
}

#[derive(Debug)]
struct Happening {
    target: Node,
    details: Details,
    is_prevented: Cell<bool>,
    is_stopped: Cell<bool>,
}

#[derive(Debug, Clone)]
pub struct Event {
    happening: Rc<Happening>,
    here: Node,
}

impl Event {
    pub fn here(&self) -> &Node {
        &self.here
    }

    pub fn target(&self) -> Option<Node> {
        Some(self.happening.target.clone())
    }

    pub fn prevent(&self) {
        self.happening.is_prevented.set(true);
    }

    pub fn stop(&self) {
        self.happening.is_stopped.set(true);
    }

    pub fn key(&self) -> String {
        self.happening.details.key.clone()
    }

    pub fn code(&self) -> String {
        self.happening.details.code.clone()
    }

    pub fn held(&self) -> Held {
        self.happening.details.held
    }

    pub fn button(&self) -> i32 {
        self.happening.details.button
    }

    pub fn position(&self) -> (f64, f64) {
        self.happening.details.position
    }

    pub fn typed(&self) -> Text {
        self.happening.details.typed.clone()
    }

    pub fn pasted(&self) -> Text {
        self.happening.details.pasted.clone()
    }

    pub fn carry(&self, _kind: &str, _what: &str) {}

    pub fn allow_drop(&self) {
        self.prevent();
    }
}

#[must_use = "a listener stops as soon as it is dropped"]
pub struct Listener(Rc<Heard>);

impl Debug for Listener {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "Listener({})", self.0.name)
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.0.is_on.set(false);
    }
}

impl Node {
    pub fn listen(&self, name: &'static str, act: impl Fn(Event) + 'static) -> Listener {
        Listener(self.listeners().add(name, false, act))
    }

    pub fn happens(&self, name: &str, details: Details) -> bool {
        let happening = Rc::new(Happening {
            target: self.clone(),
            details,
            is_prevented: Cell::new(false),
            is_stopped: Cell::new(false),
        });
        let page = body();
        PAGE.with(|listeners| listeners.tell(true, name, &page, &happening));
        let stays = STAYS.contains(&name);
        let mut here = Some(self.clone());
        while let Some(node) = here.filter(|_| !happening.is_stopped.get()) {
            node.listeners().tell(false, name, &node, &happening);
            here = node.parent().filter(|_| !stays);
        }
        if !stays && !happening.is_stopped.get() {
            PAGE.with(|listeners| listeners.tell(false, name, &page, &happening));
        }
        happening.is_prevented.get()
    }
}

pub fn listen_to_page(name: &'static str, is_first: bool, act: impl Fn(Event) + 'static) -> Listener {
    PAGE.with(|listeners| Listener(listeners.add(name, is_first, act)))
}

pub fn happens_to_page(name: &str) -> bool {
    let target = body();
    let happening = Rc::new(Happening {
        target: target.clone(),
        details: Details::default(),
        is_prevented: Cell::new(false),
        is_stopped: Cell::new(false),
    });
    for is_first in [true, false] {
        PAGE.with(|listeners| listeners.tell(is_first, name, &target, &happening));
    }
    happening.is_prevented.get()
}
