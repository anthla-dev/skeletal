use js_sys::{Array, JsString, Object};
use wasm_bindgen::prelude::*;

use super::event::{Event, Listener};
use super::text::Text;
use crate::Rectangle;

const DRAWING: &str = "http://www.w3.org/2000/svg";
const OF_A_DRAWING: [&str; 2] = ["svg", "path"];

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = document, js_name = createElement)]
    fn create(tag: &str) -> Node;
    #[wasm_bindgen(js_namespace = document, js_name = createElementNS)]
    fn create_in(space: &str, tag: &str) -> Node;
    #[wasm_bindgen(js_namespace = document, js_name = createTextNode)]
    fn create_text(text: &str) -> Node;
    #[wasm_bindgen(thread_local_v2, js_name = document)]
    static DOCUMENT: Document;

    type Document;
    #[wasm_bindgen(method, getter, js_name = activeElement)]
    fn active_element(this: &Document) -> Option<Node>;
    #[wasm_bindgen(method, getter)]
    fn body(this: &Document) -> Option<Node>;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub type Node;
    #[wasm_bindgen(method, setter, js_name = nodeValue)]
    fn set_node_value(this: &Node, text: &str);
    #[wasm_bindgen(method, getter, js_name = parentNode)]
    pub fn parent(this: &Node) -> Option<Node>;
    #[wasm_bindgen(method, js_name = insertBefore)]
    pub fn insert(this: &Node, child: &Node, before: Option<&Node>);
    #[wasm_bindgen(method)]
    pub fn remove(this: &Node);
    #[wasm_bindgen(method)]
    pub fn contains(this: &Node, other: &Node) -> bool;
    #[wasm_bindgen(method, js_name = setAttribute)]
    pub fn set(this: &Node, name: &str, value: &str);
    #[wasm_bindgen(method, js_name = removeAttribute)]
    pub fn unset(this: &Node, name: &str);
    #[wasm_bindgen(method, getter, js_name = value)]
    fn held(this: &Node) -> JsString;
    #[wasm_bindgen(method, setter, js_name = value)]
    fn hold(this: &Node, value: &JsString);
    #[wasm_bindgen(method, getter, js_name = checked)]
    pub fn is_checked(this: &Node) -> bool;
    #[wasm_bindgen(method, setter, js_name = checked)]
    fn set_checked(this: &Node, is_checked: bool);
    #[wasm_bindgen(method, js_name = showModal)]
    pub fn open(this: &Node);
    #[wasm_bindgen(method)]
    pub fn close(this: &Node);
    #[wasm_bindgen(method)]
    pub fn focus(this: &Node);
    #[wasm_bindgen(method, js_name = setSelectionRange)]
    pub fn select(this: &Node, start: usize, end: usize);
    #[wasm_bindgen(method, getter, js_name = selectionStart)]
    fn selection_start(this: &Node) -> usize;
    #[wasm_bindgen(method, getter, js_name = selectionEnd)]
    fn selection_end(this: &Node) -> usize;
    #[wasm_bindgen(method, js_name = scrollIntoView)]
    fn scroll_into_view(this: &Node, options: &Scroll);
    #[wasm_bindgen(method, js_name = getBoundingClientRect)]
    fn bounds(this: &Node) -> Bounds;
    #[wasm_bindgen(method, js_name = querySelectorAll)]
    fn find_all(this: &Node, selector: &str) -> JsValue;

    #[wasm_bindgen(js_name = DOMRect)]
    type Bounds;
    #[wasm_bindgen(method, getter)]
    fn left(this: &Bounds) -> f64;
    #[wasm_bindgen(method, getter)]
    fn top(this: &Bounds) -> f64;
    #[wasm_bindgen(method, getter)]
    fn width(this: &Bounds) -> f64;
    #[wasm_bindgen(method, getter)]
    fn height(this: &Bounds) -> f64;

    #[wasm_bindgen(extends = Object, js_name = Object)]
    type Scroll;
    #[wasm_bindgen(constructor, js_class = "Object")]
    fn new() -> Scroll;
    #[wasm_bindgen(method, setter)]
    fn set_block(this: &Scroll, block: &str);
}

impl Node {
    pub fn element(tag: &str) -> Self {
        if OF_A_DRAWING.contains(&tag) { create_in(DRAWING, tag) } else { create(tag) }
    }

    pub fn text(text: &str) -> Self {
        create_text(text)
    }

    pub fn write(&self, text: &str) {
        self.set_node_value(text);
    }

    pub fn value(&self) -> Text {
        Text(self.held())
    }

    pub fn set_value(&self, value: &Text) {
        self.hold(&value.0);
    }

    pub fn check(&self, is_checked: bool) {
        self.set_checked(is_checked);
    }

    pub fn selection(&self) -> (usize, usize) {
        (self.selection_start(), self.selection_end())
    }

    pub fn reveal(&self) {
        let options = Scroll::new();
        options.set_block("nearest");
        self.scroll_into_view(&options);
    }

    pub fn rectangle(&self) -> Rectangle {
        let bounds = self.bounds();
        Rectangle { left: bounds.left(), top: bounds.top(), width: bounds.width(), height: bounds.height() }
    }

    pub fn with_role(&self, role: &str) -> Vec<Self> {
        Array::from(&self.find_all(&format!("[role={role}]"))).iter().map(JsCast::unchecked_into).collect()
    }

    pub fn listen(&self, name: &'static str, act: impl Fn(Event) + 'static) -> Listener {
        Listener::to_node(self, name, act)
    }
}

pub fn has_focus() -> bool {
    DOCUMENT.with(|document| document.active_element().is_some_and(|focused| Some(focused) != document.body()))
}
