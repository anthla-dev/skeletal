use js_sys::Promise;
use js_sys::futures::JsFuture;
use wasm_bindgen::prelude::*;

use super::node::Node;

#[wasm_bindgen(raw_module = "../page/browser.js")]
extern "C" {
    #[wasm_bindgen(js_name = openTerminal)]
    fn open_terminal(host: &Node, font: &str, font_size: u32, hear: &Hear) -> Promise;

    #[derive(Debug)]
    type Terminal;
    #[wasm_bindgen(method)]
    fn write(this: &Terminal, text: &str);
    #[wasm_bindgen(method)]
    fn clear(this: &Terminal);
    #[wasm_bindgen(method, getter)]
    fn columns(this: &Terminal) -> usize;
    #[wasm_bindgen(method)]
    fn fit(this: &Terminal);
    #[wasm_bindgen(method)]
    fn focus(this: &Terminal);
    #[wasm_bindgen(method, js_name = setFontSize)]
    fn set_font_size(this: &Terminal, size: u32);
}

type Hear = Closure<dyn Fn(String)>;

#[derive(Debug)]
pub struct Screen {
    terminal: Terminal,
    _hear: Hear,
}

impl Screen {
    pub async fn open(host: &Node, font: &str, font_size: u32, hear: impl Fn(String) + 'static) -> Option<Self> {
        let hear = Hear::new(hear);
        let terminal = JsFuture::from(open_terminal(host, font, font_size, &hear)).await.ok()?;
        Some(Self { terminal: terminal.unchecked_into(), _hear: hear })
    }

    pub fn write(&self, text: &str) {
        self.terminal.write(text);
    }

    pub fn clear(&self) {
        self.terminal.clear();
    }

    pub fn columns(&self) -> usize {
        self.terminal.columns()
    }

    pub fn fit(&self) {
        self.terminal.fit();
    }

    pub fn focus(&self) {
        self.terminal.focus();
    }

    pub fn set_font_size(&self, size: u32) {
        self.terminal.set_font_size(size);
    }
}
