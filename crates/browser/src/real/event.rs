use js_sys::JsString;
use wasm_bindgen::prelude::*;

use super::node::Node;
use super::text::Text;
use crate::Held;

const PLAIN_TEXT: &str = "text/plain";
const MOVE: &str = "move";

#[wasm_bindgen(raw_module = "../page/browser.js")]
extern "C" {
    #[wasm_bindgen(js_name = listenToPage)]
    fn listen(name: &str, act: &Act, is_first: bool);
    #[wasm_bindgen(js_name = end)]
    fn stop_listening_to_page(act: &Act);
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(thread_local_v2, js_namespace = document, js_name = documentElement)]
    static PAGE: Node;

    #[wasm_bindgen(method, js_name = addEventListener)]
    fn start_listening(this: &Node, name: &str, act: &Act);
    #[wasm_bindgen(method, js_name = removeEventListener)]
    fn stop_listening(this: &Node, name: &str, act: &Act);

    #[derive(Debug, Clone)]
    #[wasm_bindgen(js_name = Event)]
    type Happening;
    #[wasm_bindgen(method, getter)]
    fn target(this: &Happening) -> Option<Node>;
    #[wasm_bindgen(method, js_name = preventDefault)]
    fn prevent_default(this: &Happening);
    #[wasm_bindgen(method, js_name = stopPropagation)]
    fn stop_propagation(this: &Happening);
    #[wasm_bindgen(method, getter)]
    fn key(this: &Happening) -> Option<String>;
    #[wasm_bindgen(method, getter)]
    fn code(this: &Happening) -> Option<String>;
    #[wasm_bindgen(method, getter, js_name = ctrlKey)]
    fn ctrl_key(this: &Happening) -> Option<bool>;
    #[wasm_bindgen(method, getter, js_name = metaKey)]
    fn meta_key(this: &Happening) -> Option<bool>;
    #[wasm_bindgen(method, getter, js_name = altKey)]
    fn alt_key(this: &Happening) -> Option<bool>;
    #[wasm_bindgen(method, getter, js_name = shiftKey)]
    fn shift_key(this: &Happening) -> Option<bool>;
    #[wasm_bindgen(method, getter)]
    fn button(this: &Happening) -> Option<i32>;
    #[wasm_bindgen(method, getter, js_name = clientX)]
    fn client_x(this: &Happening) -> Option<f64>;
    #[wasm_bindgen(method, getter, js_name = clientY)]
    fn client_y(this: &Happening) -> Option<f64>;
    #[wasm_bindgen(method, getter)]
    fn data(this: &Happening) -> Option<JsString>;
    #[wasm_bindgen(method, getter, js_name = clipboardData)]
    fn clipboard_data(this: &Happening) -> Option<Transfer>;
    #[wasm_bindgen(method, getter, js_name = dataTransfer)]
    fn data_transfer(this: &Happening) -> Option<Transfer>;

    #[wasm_bindgen(js_name = DataTransfer)]
    type Transfer;
    #[wasm_bindgen(method, js_name = getData)]
    fn data_of(this: &Transfer, kind: &str) -> JsString;
    #[wasm_bindgen(method, js_name = setData)]
    fn set_data(this: &Transfer, kind: &str, data: &str);
    #[wasm_bindgen(method, setter, js_name = effectAllowed)]
    fn set_allowed_effect(this: &Transfer, effect: &str);
    #[wasm_bindgen(method, setter, js_name = dropEffect)]
    fn set_drop_effect(this: &Transfer, effect: &str);
}

type Act = Closure<dyn Fn(Happening)>;

#[derive(Debug, Clone)]
pub struct Event {
    happening: Happening,
    here: Node,
}

impl Event {
    pub fn here(&self) -> &Node {
        &self.here
    }

    pub fn target(&self) -> Option<Node> {
        self.happening.target()
    }

    pub fn prevent(&self) {
        self.happening.prevent_default();
    }

    pub fn stop(&self) {
        self.happening.stop_propagation();
    }

    pub fn key(&self) -> String {
        self.happening.key().unwrap_or_default()
    }

    pub fn code(&self) -> String {
        self.happening.code().unwrap_or_default()
    }

    pub fn held(&self) -> Held {
        let is_held = Option::unwrap_or_default;
        Held {
            ctrl: is_held(self.happening.ctrl_key()),
            meta: is_held(self.happening.meta_key()),
            alt: is_held(self.happening.alt_key()),
            shift: is_held(self.happening.shift_key()),
        }
    }

    pub fn button(&self) -> i32 {
        self.happening.button().unwrap_or_default()
    }

    pub fn position(&self) -> (f64, f64) {
        (self.happening.client_x().unwrap_or_default(), self.happening.client_y().unwrap_or_default())
    }

    pub fn typed(&self) -> Text {
        self.happening.data().map_or_default(Text)
    }

    pub fn pasted(&self) -> Text {
        self.happening.clipboard_data().map_or_default(|copied| Text(copied.data_of(PLAIN_TEXT)))
    }

    pub fn carry(&self, kind: &str, what: &str) {
        if let Some(carried) = self.happening.data_transfer() {
            carried.set_data(kind, what);
            carried.set_allowed_effect(MOVE);
        }
    }

    pub fn allow_drop(&self) {
        self.prevent();
        if let Some(carried) = self.happening.data_transfer() {
            carried.set_drop_effect(MOVE);
        }
    }
}

#[derive(Debug)]
enum Place {
    Node(Node),
    Page,
}

#[derive(Debug)]
#[must_use = "a listener stops as soon as it is dropped"]
pub struct Listener {
    place: Place,
    name: &'static str,
    act: Act,
}

impl Listener {
    pub(super) fn to_node(node: &Node, name: &'static str, act: impl Fn(Event) + 'static) -> Self {
        let here = node.clone();
        let act = Act::new(move |happening| act(Event { happening, here: here.clone() }));
        node.start_listening(name, &act);
        Self { place: Place::Node(node.clone()), name, act }
    }
}

pub fn listen_to_page(name: &'static str, is_first: bool, act: impl Fn(Event) + 'static) -> Listener {
    let act = Act::new(move |happening| act(Event { happening, here: PAGE.with(Node::clone) }));
    listen(name, &act, is_first);
    Listener { place: Place::Page, name, act }
}

impl Drop for Listener {
    fn drop(&mut self) {
        match &self.place {
            Place::Node(node) => node.stop_listening(self.name, &self.act),
            Place::Page => stop_listening_to_page(&self.act),
        }
    }
}
