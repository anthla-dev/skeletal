use std::rc::Rc;

use js_sys::futures::JsFuture;
use js_sys::{Array, JsString, Promise, Uint8Array};
use wasm_bindgen::prelude::*;
use web_sys::MessageEvent;

use super::{Bytes, Memory, Module, Text};
use crate::{Heard, Inbox, Kind, Letter, Message};

#[wasm_bindgen(raw_module = "../page/browser.js")]
extern "C" {
    #[wasm_bindgen(js_name = startWorker)]
    fn start_worker(name: &str) -> web_sys::Worker;
    #[wasm_bindgen(js_name = end)]
    fn stop_worker(worker: &web_sys::Worker);
    #[wasm_bindgen(js_name = loadRunner)]
    fn start_loading_runner() -> Promise;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = Object)]
    type Envelope;
    #[wasm_bindgen(constructor, js_class = "Object")]
    fn new() -> Envelope;
    #[wasm_bindgen(method, getter)]
    fn text(this: &Envelope) -> Option<String>;
    #[wasm_bindgen(method, setter)]
    fn set_text(this: &Envelope, text: &str);
    #[wasm_bindgen(method, getter)]
    fn module(this: &Envelope) -> Option<Module>;
    #[wasm_bindgen(method, setter)]
    fn set_module(this: &Envelope, module: Option<&Module>);
    #[wasm_bindgen(method, getter)]
    fn memories(this: &Envelope) -> Option<Array>;
    #[wasm_bindgen(method, setter)]
    fn set_memories(this: &Envelope, memories: Array);
    #[wasm_bindgen(method, getter)]
    fn letters(this: &Envelope) -> Option<Array>;
    #[wasm_bindgen(method, setter)]
    fn set_letters(this: &Envelope, letters: Array);

    type Failure;
    #[wasm_bindgen(method, getter)]
    fn message(this: &Failure) -> Option<String>;
}

pub async fn load_runner() -> Option<Module> {
    JsFuture::from(start_loading_runner()).await.ok().map(JsCast::unchecked_into)
}

fn to_script(message: Message) -> Envelope {
    let envelope = Envelope::new();
    envelope.set_text(&message.text);
    envelope.set_module(message.module.as_ref());
    envelope.set_memories(message.memories.into_iter().map(|Memory(buffer)| buffer).collect());
    let letters = message.letters.into_iter().map(|letter| match letter {
        Letter::Text(Text(text)) => JsValue::from(text),
        Letter::Bytes(Bytes(bytes)) => bytes.into(),
    });
    envelope.set_letters(letters.collect());
    envelope
}

fn from_script(envelope: &Envelope) -> Message {
    let letter = |letter: JsValue| match letter.dyn_into::<JsString>() {
        Ok(text) => Letter::Text(Text(text)),
        Err(bytes) => Letter::Bytes(Bytes(bytes.unchecked_into::<Uint8Array>())),
    };
    Message {
        text: envelope.text().unwrap_or_default(),
        module: envelope.module(),
        memories: envelope.memories().unwrap_or_default().iter().map(Memory::from).collect(),
        letters: envelope.letters().unwrap_or_default().iter().map(letter).collect(),
    }
}

#[derive(Debug)]
pub struct Worker {
    thread: web_sys::Worker,
    said: Rc<Inbox<Heard>>,
    _on_message: Closure<dyn FnMut(MessageEvent)>,
    _on_error: Closure<dyn FnMut(Failure)>,
}

impl Worker {
    pub fn start(kind: Kind) -> Self {
        let thread = start_worker(kind.name());
        let said = Rc::new(Inbox::default());
        let inbox = Rc::clone(&said);
        let on_message = Closure::new(move |event: MessageEvent| {
            inbox.put(Heard::Said(from_script(event.data().unchecked_ref())));
        });
        let inbox = Rc::clone(&said);
        let on_error = Closure::new(move |failure: Failure| {
            inbox.put(Heard::Failed(failure.message().unwrap_or_default()));
        });
        thread.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        thread.set_onerror(Some(on_error.as_ref().unchecked_ref()));
        Self { thread, said, _on_message: on_message, _on_error: on_error }
    }

    pub fn post(&self, message: Message) {
        if let Err(error) = self.thread.post_message(&to_script(message)) {
            self.said.put(Heard::Failed(js_sys::Error::from(error).message().into()));
        }
    }

    pub fn is_silent(&self) -> bool {
        self.said.is_empty()
    }

    pub async fn hear(&self) -> Heard {
        self.said.take().await
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.thread.set_onmessage(None);
        self.thread.set_onerror(None);
        stop_worker(&self.thread);
    }
}
