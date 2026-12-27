use std::cell::{Cell, OnceCell, RefCell};
use std::collections::VecDeque;
use std::fmt::{self, Debug, Formatter};
use std::rc::{Rc, Weak};

use browser::{Event, Node};

use crate::Element;
use crate::html::{Handler, Part};
use crate::patch::{Patcher, Shown};

pub trait App: Sized + 'static {
    fn view(&self) -> Element<Self>;

    fn changed(&mut self) {}

    fn drawn(&mut self) {}
}

type Update<A> = Box<dyn FnOnce(&mut A)>;

pub struct Page<A: App> {
    app: OnceCell<RefCell<A>>,
    root: Node,
    shown: RefCell<Vec<Shown<A>>>,
    updates: RefCell<VecDeque<Update<A>>>,
    is_busy: Cell<bool>,
    is_patching: Cell<bool>,
}

impl<A: App> Debug for Page<A> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "Page({:?})", self.root)
    }
}

impl<A: App> Page<A> {
    pub fn start(root: &Node, make: impl FnOnce(Link<A>) -> A) -> Rc<Self> {
        let page = Rc::new(Self {
            app: OnceCell::new(),
            root: root.clone(),
            shown: RefCell::default(),
            updates: RefCell::default(),
            is_busy: Cell::new(true),
            is_patching: Cell::new(false),
        });
        let app = RefCell::new(make(Link(Rc::downgrade(&page))));
        page.settle(page.app.get_or_init(|| app));
        page
    }

    pub fn is_busy(&self) -> bool {
        self.is_busy.get()
    }

    fn next_update(&self) -> Option<Update<A>> {
        self.updates.borrow_mut().pop_front()
    }

    fn settle(self: &Rc<Self>, app: &RefCell<A>) {
        loop {
            while let Some(update) = self.next_update() {
                update(&mut app.borrow_mut());
            }
            app.borrow_mut().changed();
            self.draw(app.borrow().view());
            app.borrow_mut().drawn();
            if self.updates.borrow().is_empty() {
                return self.is_busy.set(false);
            }
        }
    }

    fn draw(self: &Rc<Self>, view: Element<A>) {
        let mut patcher = Patcher::new(Rc::downgrade(self));
        let mut next = Vec::new();
        view.add_to(&mut next);
        self.is_patching.set(true);
        patcher.patch_children(&self.root, &mut self.shown.borrow_mut(), next);
        self.is_patching.set(false);
        patcher.finish();
    }

    fn update(self: &Rc<Self>, act: impl FnOnce(&mut A) + 'static) {
        self.updates.borrow_mut().push_back(Box::new(act));
        if let Some(app) = self.app.get().filter(|_| !self.is_busy.replace(true)) {
            self.settle(app);
        }
    }

    pub(crate) fn hear(self: &Rc<Self>, act: Handler<A>, event: Event) {
        if !self.is_patching.get() {
            self.update(move |app| act(app, &event));
        }
    }
}

pub struct Link<A: App>(Weak<Page<A>>);

impl<A: App> Default for Link<A> {
    fn default() -> Self {
        Self(Weak::new())
    }
}

impl<A: App> Clone for Link<A> {
    fn clone(&self) -> Self {
        Self(Weak::clone(&self.0))
    }
}

impl<A: App> Debug for Link<A> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("Link")
    }
}

impl<A: App> Link<A> {
    pub fn update(&self, act: impl FnOnce(&mut A) + 'static) {
        if let Some(page) = self.0.upgrade() {
            page.update(act);
        }
    }

    pub fn read<T>(&self, read: impl FnOnce(&A) -> T) -> Option<T> {
        let page = self.0.upgrade()?;
        let app = page.app.get()?.try_borrow().ok()?;
        Some(read(&app))
    }
}
