use std::any::Any;
use std::borrow::Cow;
use std::rc::Rc;

use browser::{Event, Node, Text};

pub(crate) type Written = Cow<'static, str>;
pub(crate) type Attribute = (&'static str, Written);

pub(crate) type Handler<A> = Rc<dyn Fn(&mut A, &Event)>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    Here,
    Page { is_first: bool },
}

pub(crate) struct Listening<A> {
    pub(crate) place: Place,
    pub(crate) name: &'static str,
    pub(crate) act: Handler<A>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Field {
    Text(Text),
    Switch(bool),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Whole,
    Selecting(usize),
}

pub struct Element<A>(pub(crate) Box<Parts<A>>);

pub(crate) struct Parts<A> {
    pub(crate) tag: &'static str,
    pub(crate) key: Option<Written>,
    pub(crate) attributes: Vec<Attribute>,
    pub(crate) field: Option<Field>,
    pub(crate) is_open: bool,
    pub(crate) focus: Option<Focus>,
    pub(crate) is_revealed: bool,
    pub(crate) listeners: Vec<Listening<A>>,
    pub(crate) children: Vec<Html<A>>,
    pub(crate) held: Option<Node>,
}

pub enum Html<A> {
    Text(Written),
    Element(Element<A>),
    Memo(Memo<A>),
}

impl<A> From<Element<A>> for Html<A> {
    fn from(element: Element<A>) -> Self {
        Self::Element(element)
    }
}

impl<A> Html<A> {
    pub(crate) fn key(&self) -> Option<&Written> {
        match self {
            Self::Text(_) => None,
            Self::Element(element) => element.0.key.as_ref(),
            Self::Memo(memo) => Some(&memo.key),
        }
    }
}

#[derive(Clone)]
pub(crate) struct Inputs {
    inputs: Rc<dyn Any>,
    are_same: fn(&dyn Any, &dyn Any) -> bool,
}

impl PartialEq for Inputs {
    fn eq(&self, other: &Self) -> bool {
        (self.are_same)(&*self.inputs, &*other.inputs)
    }
}

pub struct Memo<A> {
    pub(crate) key: Written,
    pub(crate) inputs: Inputs,
    pub(crate) draw: Box<dyn FnOnce() -> Element<A>>,
}

pub fn memo<A: 'static, I: PartialEq + 'static>(
    key: impl Into<Written>,
    inputs: I,
    draw: fn(&I) -> Element<A>,
) -> Html<A> {
    fn are_same<I: PartialEq + 'static>(one: &dyn Any, other: &dyn Any) -> bool {
        one.downcast_ref::<I>().zip(other.downcast_ref()).is_some_and(|(one, other)| one == other)
    }
    let inputs = Rc::new(inputs);
    let known = Rc::clone(&inputs);
    Html::Memo(Memo {
        key: key.into(),
        inputs: Inputs { inputs, are_same: are_same::<I> },
        draw: Box::new(move || draw(&known)),
    })
}

pub trait Value {
    fn write(self) -> Option<Written>;
}

impl Value for &'static str {
    fn write(self) -> Option<Written> {
        Some(self.into())
    }
}

impl Value for String {
    fn write(self) -> Option<Written> {
        Some(self.into())
    }
}

impl Value for bool {
    fn write(self) -> Option<Written> {
        Some(if self { "true" } else { "false" }.into())
    }
}

impl<T: Value> Value for Option<T> {
    fn write(self) -> Option<Written> {
        self.and_then(T::write)
    }
}

pub trait Part<A> {
    fn add_to(self, children: &mut Vec<Html<A>>);
}

impl<A> Part<A> for Html<A> {
    #[inline(never)]
    fn add_to(self, children: &mut Vec<Self>) {
        children.push(self);
    }
}

impl<A> Part<A> for Element<A> {
    fn add_to(self, children: &mut Vec<Html<A>>) {
        Html::Element(self).add_to(children);
    }
}

impl<A> Part<A> for &'static str {
    fn add_to(self, children: &mut Vec<Html<A>>) {
        Html::Text(self.into()).add_to(children);
    }
}

impl<A> Part<A> for String {
    fn add_to(self, children: &mut Vec<Html<A>>) {
        Html::Text(self.into()).add_to(children);
    }
}

impl<A, T: Part<A>> Part<A> for Option<T> {
    fn add_to(self, children: &mut Vec<Html<A>>) {
        match self {
            Some(part) => part.add_to(children),
            None => "".add_to(children),
        }
    }
}

impl<A, T: Part<A>> Part<A> for Vec<T> {
    fn add_to(self, children: &mut Vec<Html<A>>) {
        for part in self {
            part.add_to(children);
        }
    }
}

macro_rules! numbers {
    ($($number:ty)*) => {
        $(impl Value for $number {
            fn write(self) -> Option<Written> {
                self.to_string().write()
            }
        }

        impl<A> Part<A> for $number {
            fn add_to(self, children: &mut Vec<Html<A>>) {
                self.to_string().add_to(children);
            }
        })*
    };
}

numbers! { usize u32 u64 }

impl<A> Parts<A> {
    #[inline(never)]
    fn write(&mut self, name: &'static str, value: Written) {
        self.attributes.push((name, value));
    }

    #[inline(never)]
    fn hear(&mut self, place: Place, name: &'static str, act: Handler<A>) {
        self.listeners.push(Listening { place, name, act });
    }
}

impl<A> Element<A> {
    #[inline(never)]
    pub fn new(tag: &'static str) -> Self {
        Self(Box::new(Parts {
            tag,
            key: None,
            attributes: Vec::new(),
            field: None,
            is_open: false,
            focus: None,
            is_revealed: false,
            listeners: Vec::new(),
            children: Vec::new(),
            held: None,
        }))
    }

    pub fn key(mut self, key: impl Into<Written>) -> Self {
        self.0.key = Some(key.into());
        self
    }

    pub fn set(mut self, name: &'static str, value: impl Value) -> Self {
        if let Some(value) = value.write() {
            self.0.write(name, value);
        }
        self
    }

    pub fn class(self, names: impl Value) -> Self {
        self.set("class", names)
    }

    pub fn flag(self, name: &'static str, is_set: bool) -> Self {
        self.set(name, is_set.then_some(""))
    }

    pub fn value(mut self, value: Text) -> Self {
        self.0.field = Some(Field::Text(value));
        self
    }

    pub fn checked(mut self, is_checked: bool) -> Self {
        self.0.field = Some(Field::Switch(is_checked));
        self
    }

    pub fn open(mut self, is_open: bool) -> Self {
        self.0.is_open = is_open;
        self
    }

    pub fn focus(mut self, focus: Option<Focus>) -> Self {
        self.0.focus = focus;
        self
    }

    pub fn reveal(mut self, is_revealed: bool) -> Self {
        self.0.is_revealed = is_revealed;
        self
    }

    pub fn hold(mut self, node: &Node) -> Self {
        self.0.held = Some(node.clone());
        self
    }

    fn listen(mut self, place: Place, name: &'static str, act: impl Fn(&mut A, &Event) + 'static) -> Self {
        self.0.hear(place, name, Rc::new(act));
        self
    }

    pub fn on(self, name: &'static str, act: impl Fn(&mut A, &Event) + 'static) -> Self {
        self.listen(Place::Here, name, act)
    }

    pub fn on_page(self, name: &'static str, act: impl Fn(&mut A, &Event) + 'static) -> Self {
        self.listen(Place::Page { is_first: false }, name, act)
    }

    pub fn on_page_first(self, name: &'static str, act: impl Fn(&mut A, &Event) + 'static) -> Self {
        self.listen(Place::Page { is_first: true }, name, act)
    }

    pub fn with(mut self, part: impl Part<A>) -> Self {
        part.add_to(&mut self.0.children);
        self
    }
}
