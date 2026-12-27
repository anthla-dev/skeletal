use js_sys::futures::{JsFuture, future_to_promise};
use js_sys::{JsString, Promise};
use wasm_bindgen::prelude::*;

use super::node::Node;
use super::text::Text;
use crate::{Asked, Edited};

#[wasm_bindgen(raw_module = "../page/browser.js")]
extern "C" {
    #[wasm_bindgen(js_name = loadEditors)]
    fn load_editors() -> Promise;
}

#[wasm_bindgen]
extern "C" {
    #[derive(Debug, Clone)]
    pub type Editors;
    #[wasm_bindgen(method, js_name = openEditor)]
    fn open(this: &Editors, host: &Node, is_main: bool, changed: &Changed, moved: &Moved, told: &Told) -> CodeEditor;
    #[wasm_bindgen(method, js_name = answerQuestions)]
    fn answer(this: &Editors, ask: &Ask);

    #[derive(Debug)]
    type CodeEditor;
    #[wasm_bindgen(method)]
    fn show(this: &CodeEditor, path: &str, language: &str, text: &JsString);
    #[wasm_bindgen(method)]
    fn write(this: &CodeEditor, text: &JsString);
    #[wasm_bindgen(method)]
    fn cut(this: &CodeEditor, units: usize);
    #[wasm_bindgen(method)]
    fn reset(this: &CodeEditor, text: &JsString);
    #[wasm_bindgen(method)]
    fn forget(this: &CodeEditor, path: &str);
    #[wasm_bindgen(method)]
    fn configure(this: &CodeEditor, options: &str);
    #[wasm_bindgen(method)]
    fn mark(this: &CodeEditor, markers: &str);
    #[wasm_bindgen(method)]
    fn reveal(this: &CodeEditor, line: u32, column: u32, is_polite: bool);
    #[wasm_bindgen(method)]
    fn focus(this: &CodeEditor);
    #[wasm_bindgen(method)]
    fn close(this: &CodeEditor);
}

type Changed = Closure<dyn Fn(JsString)>;
type Moved = Closure<dyn Fn(usize)>;
type Told = Closure<dyn Fn(String)>;
type Ask = Closure<dyn Fn(String, Option<String>, u32, u32) -> Promise>;

#[derive(Debug)]
#[must_use = "nobody answers once this is dropped"]
pub struct Answers {
    _ask: Ask,
}

impl Editors {
    pub async fn load() -> Result<Self, String> {
        match JsFuture::from(load_editors()).await {
            Ok(editors) => Ok(editors.unchecked_into()),
            Err(why) => Err(why.as_string().unwrap_or_default()),
        }
    }

    pub fn answer_with<F>(&self, answer: impl Fn(Asked) -> F + 'static) -> Answers
    where
        F: Future<Output = Option<String>> + 'static,
    {
        let ask = Ask::new(move |about, trigger, line, column| {
            let answer = answer(Asked { about, trigger, line, column });
            future_to_promise(async move { Ok(answer.await.map_or(JsValue::NULL, JsValue::from)) })
        });
        self.answer(&ask);
        Answers { _ask: ask }
    }
}

#[derive(Debug)]
pub struct Editor {
    editor: CodeEditor,
    _acts: (Changed, Moved, Told),
}

impl Editor {
    pub fn open(editors: &Editors, host: &Node, is_main: bool, hear: impl Fn(Edited) + Clone + 'static) -> Self {
        let (typed, moved) = (hear.clone(), hear.clone());
        let changed = Changed::new(move |text| typed(Edited::Text(Text(text))));
        let moved = Moved::new(move |units| moved(Edited::Cursor(units)));
        let told = Told::new(move |name| hear(Edited::Command(name)));
        Self { editor: editors.open(host, is_main, &changed, &moved, &told), _acts: (changed, moved, told) }
    }

    pub fn show(&self, path: &str, language: &str, text: &Text) {
        self.editor.show(path, language, &text.0);
    }

    pub fn write(&self, text: &Text) {
        self.editor.write(&text.0);
    }

    pub fn cut(&self, units: usize) {
        self.editor.cut(units);
    }

    pub fn reset(&self, text: &Text) {
        self.editor.reset(&text.0);
    }

    pub fn forget(&self, path: &str) {
        self.editor.forget(path);
    }

    pub fn configure(&self, options: &str) {
        self.editor.configure(options);
    }

    pub fn mark(&self, markers: &str) {
        self.editor.mark(markers);
    }

    pub fn reveal(&self, line: u32, column: u32, is_polite: bool) {
        self.editor.reveal(line, column, is_polite);
    }

    pub fn focus(&self) {
        self.editor.focus();
    }
}

impl Drop for Editor {
    fn drop(&mut self) {
        self.editor.close();
    }
}
