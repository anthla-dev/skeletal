use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fmt::{self, Debug, Formatter};
use std::future::ready;
use std::pin::Pin;
use std::rc::Rc;

use super::node::Node;
use super::text::Text;
use crate::{Asked, Edited};

type Answer = Pin<Box<dyn Future<Output = Option<String>>>>;
type Answerer = Rc<dyn Fn(Asked) -> Answer>;

struct Inside {
    host: Node,
    hear: Box<dyn Fn(Edited)>,
    path: RefCell<String>,
    texts: RefCell<BTreeMap<String, (String, Text)>>,
    options: RefCell<String>,
    markers: RefCell<String>,
    revealed: Cell<Option<(u32, u32, bool)>>,
    resets: Cell<usize>,
}

thread_local! {
    static MAIN: RefCell<Option<Rc<Inside>>> = const { RefCell::new(None) };
    static OTHER: RefCell<Option<Rc<Inside>>> = const { RefCell::new(None) };
    static WHY_NOT_LOADED: RefCell<Option<String>> = const { RefCell::new(None) };
    static ANSWERER: RefCell<Option<Answerer>> = const { RefCell::new(None) };
}

#[derive(Debug, Clone, Default)]
pub struct Editors;

#[derive(Debug)]
#[must_use = "nobody answers once this is dropped"]
pub struct Answers;

pub fn lose_editors(why: Option<&str>) {
    WHY_NOT_LOADED.replace(why.map(Into::into));
}

impl Editors {
    pub async fn load() -> Result<Self, String> {
        ready(()).await;
        WHY_NOT_LOADED.with_borrow(Clone::clone).map_or(Ok(Self), Err)
    }

    pub fn answer_with<F>(&self, answer: impl Fn(Asked) -> F + 'static) -> Answers
    where
        F: Future<Output = Option<String>> + 'static,
    {
        ANSWERER.replace(Some(Rc::new(move |asked| Box::pin(answer(asked)))));
        Answers
    }
}

impl Drop for Answers {
    fn drop(&mut self) {
        ANSWERER.take();
    }
}

pub fn ask_language(about: &str, trigger: Option<&str>, line: u32, column: u32) -> Option<Answer> {
    let answerer = ANSWERER.with_borrow(Clone::clone)?;
    Some(answerer(Asked { about: about.into(), trigger: trigger.map(Into::into), line, column }))
}

pub struct Editor(Rc<Inside>);

impl Debug for Editor {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "Editor({})", self.0.path.borrow())
    }
}

#[expect(clippy::panic, reason = "a test that looks for what isn't there has failed")]
pub fn main_editor() -> Editor {
    Editor(MAIN.with_borrow(Clone::clone).unwrap_or_else(|| panic!("the editor isn't there yet")))
}

#[expect(clippy::panic, reason = "a test that looks for what isn't there has failed")]
pub fn template_editor() -> Editor {
    Editor(OTHER.with_borrow(Clone::clone).unwrap_or_else(|| panic!("the editor of the template isn't there")))
}

impl Editor {
    pub fn open(_editors: &Editors, host: &Node, is_main: bool, hear: impl Fn(Edited) + Clone + 'static) -> Self {
        assert!(host.is_on_the_page(), "an editor has to be on the page to be drawn");
        host.set("tabindex", "0");
        let inside = Rc::new(Inside {
            host: host.clone(),
            hear: Box::new(hear),
            path: RefCell::default(),
            texts: RefCell::default(),
            options: RefCell::default(),
            markers: RefCell::default(),
            revealed: Cell::default(),
            resets: Cell::default(),
        });
        let place = if is_main { &MAIN } else { &OTHER };
        place.replace(Some(Rc::clone(&inside)));
        Self(inside)
    }

    pub fn show(&self, path: &str, language: &str, text: &Text) {
        self.0.path.replace(path.into());
        self.0.markers.take();
        self.0.texts.borrow_mut().insert(path.into(), (language.into(), text.clone()));
    }

    #[expect(clippy::panic, reason = "a test that looks for what isn't there has failed")]
    fn change(&self, change: impl FnOnce(&mut Text)) {
        let path = self.0.path.borrow();
        let mut texts = self.0.texts.borrow_mut();
        change(&mut texts.get_mut(&*path).unwrap_or_else(|| panic!("no text is shown")).1);
    }

    pub fn write(&self, text: &Text) {
        self.change(|shown| shown.clone_from(text));
    }

    pub fn cut(&self, units: usize) {
        self.change(|shown| *shown = shown.first_units(units));
    }

    pub fn reset(&self, text: &Text) {
        self.0.resets.set(self.0.resets.get() + 1);
        self.write(text);
    }

    pub fn forget(&self, path: &str) {
        assert!(*self.0.path.borrow() != path, "the text that shows can't go");
        self.0.texts.borrow_mut().remove(path);
    }

    pub fn configure(&self, options: &str) {
        self.0.options.replace(options.into());
    }

    pub fn mark(&self, markers: &str) {
        self.0.markers.replace(markers.into());
    }

    pub fn reveal(&self, line: u32, column: u32, is_polite: bool) {
        self.0.revealed.set(Some((line, column, is_polite)));
        if !is_polite || !super::has_focus() {
            self.focus();
        }
    }

    pub fn focus(&self) {
        self.0.host.focus();
    }

    pub fn has_focus(&self) -> bool {
        super::focused().as_ref() == Some(&self.0.host)
    }

    pub fn path(&self) -> String {
        self.0.path.borrow().clone()
    }

    pub fn language(&self) -> String {
        self.0.texts.borrow().get(&self.path()).map_or_default(|(language, _)| language.clone())
    }

    pub fn text(&self) -> String {
        self.0.texts.borrow().get(&self.path()).map_or_default(|(_, text)| text.read())
    }

    pub fn known(&self) -> Vec<String> {
        self.0.texts.borrow().keys().cloned().collect()
    }

    pub fn options(&self) -> String {
        self.0.options.borrow().clone()
    }

    pub fn markers(&self) -> String {
        self.0.markers.borrow().clone()
    }

    pub fn revealed(&self) -> Option<(u32, u32, bool)> {
        self.0.revealed.take()
    }

    pub fn resets(&self) -> usize {
        self.0.resets.get()
    }

    pub fn types(&self, text: &str) {
        self.write(&text.into());
        (self.0.hear)(Edited::Text(text.into()));
    }

    pub fn moves(&self, units: usize) {
        (self.0.hear)(Edited::Cursor(units));
    }

    pub fn commands(&self, name: &str) {
        (self.0.hear)(Edited::Command(name.into()));
    }
}
