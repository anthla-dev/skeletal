use std::cell::{Cell, RefCell};
use std::fmt::{self, Debug, Formatter};
use std::future::ready;
use std::rc::Rc;

use super::node::Node;

struct Inside {
    host: Node,
    hear: Box<dyn Fn(String)>,
    shown: RefCell<String>,
    font_size: Cell<u32>,
}

thread_local! {
    static SCREEN: RefCell<Option<Rc<Inside>>> = const { RefCell::new(None) };
    static IS_OFFLINE: Cell<bool> = const { Cell::new(false) };
}

#[derive(Clone)]
pub struct Screen(Rc<Inside>);

impl Debug for Screen {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "Screen({:?})", self.0.shown.borrow())
    }
}

pub fn has_screen() -> bool {
    SCREEN.with_borrow(Option::is_some)
}

#[expect(clippy::panic, reason = "a test that looks for what isn't there has failed")]
pub fn screen() -> Screen {
    Screen(SCREEN.with_borrow(Clone::clone).unwrap_or_else(|| panic!("the terminal isn't there yet")))
}

pub fn lose_screens(are_lost: bool) {
    IS_OFFLINE.set(are_lost);
}

impl Screen {
    pub async fn open(host: &Node, _font: &str, font_size: u32, hear: impl Fn(String) + 'static) -> Option<Self> {
        ready(()).await;
        if IS_OFFLINE.get() {
            return None;
        }
        host.set("tabindex", "0");
        let inside = Inside {
            host: host.clone(),
            hear: Box::new(hear),
            shown: RefCell::default(),
            font_size: Cell::new(font_size),
        };
        let inside = Rc::new(inside);
        SCREEN.replace(Some(Rc::clone(&inside)));
        Some(Self(inside))
    }

    pub fn write(&self, text: &str) {
        self.0.shown.borrow_mut().push_str(text);
    }

    pub fn clear(&self) {
        self.0.shown.take();
    }

    pub fn columns(&self) -> usize {
        80
    }

    pub fn fit(&self) {}

    pub fn focus(&self) {
        self.0.host.focus();
    }

    pub fn set_font_size(&self, size: u32) {
        self.0.font_size.set(size);
    }

    pub fn has_focus(&self) -> bool {
        super::focused().as_ref() == Some(&self.0.host)
    }

    pub fn font_size(&self) -> u32 {
        self.0.font_size.get()
    }

    pub fn shows(&self) -> String {
        self.0.shown.borrow().clone()
    }

    pub fn types(&self, keys: &str) {
        (self.0.hear)(keys.into());
    }
}
