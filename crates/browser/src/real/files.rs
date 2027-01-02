use js_sys::futures::JsFuture;
use js_sys::{Array, Function, Object, Promise};
use wasm_bindgen::prelude::*;

use super::node::Node;
use super::text::Text;
use super::{sleep, spawn};

const KEPT_MS: f64 = 1000.0;

#[wasm_bindgen]
extern "C" {
    #[derive(Debug, Clone)]
    #[wasm_bindgen(js_name = Blob)]
    type Blob;
    #[wasm_bindgen(constructor)]
    fn new(parts: &Array, options: &Kind) -> Blob;
    #[wasm_bindgen(method, getter)]
    fn size(this: &Blob) -> f64;
    #[wasm_bindgen(method, getter)]
    fn name(this: &Blob) -> String;
    #[wasm_bindgen(method)]
    fn text(this: &Blob) -> Promise;
    #[wasm_bindgen(js_namespace = URL, js_name = createObjectURL)]
    fn address_of(contents: &Blob) -> String;
    #[wasm_bindgen(js_namespace = URL, js_name = revokeObjectURL)]
    fn forget(address: &str);

    #[wasm_bindgen(extends = Object, js_name = Object)]
    type Kind;
    #[wasm_bindgen(constructor, js_class = "Object")]
    fn new() -> Kind;
    #[wasm_bindgen(method, setter, js_name = type)]
    fn set_kind(this: &Kind, kind: &str);

    type FileList;
    #[wasm_bindgen(method)]
    fn item(this: &FileList, index: u32) -> Option<Blob>;

    #[wasm_bindgen(method)]
    fn click(this: &Node);
    #[wasm_bindgen(method, js_name = addEventListener)]
    fn tell(this: &Node, name: &str, listener: &Function);
    #[wasm_bindgen(method, getter)]
    fn files(this: &Node) -> FileList;
}

#[derive(Debug, Clone)]
pub struct File(Blob);

impl File {
    pub fn name(&self) -> String {
        self.0.name()
    }

    pub fn bytes(&self) -> f64 {
        self.0.size()
    }

    pub async fn read(&self) -> Option<Text> {
        JsFuture::from(self.0.text()).await.ok().map(|text| Text(text.unchecked_into()))
    }
}

pub async fn pick_file(kinds: &str) -> Option<File> {
    let input = Node::element("input");
    input.set("type", "file");
    input.set("accept", kinds);
    let picked = Promise::new(&mut |picked, _| {
        input.tell("change", &picked);
        input.tell("cancel", &picked);
        input.click();
    });
    JsFuture::from(picked).await.ok()?;
    input.files().item(0).map(File)
}

#[derive(Debug, Clone)]
pub struct Download(Blob);

impl Download {
    pub fn new(parts: &[Text], kind: &str) -> Self {
        let options = Kind::new();
        options.set_kind(kind);
        Self(Blob::new(&parts.iter().map(|Text(part)| part).collect(), &options))
    }

    pub fn bytes(&self) -> f64 {
        self.0.size()
    }

    pub fn save_as(&self, name: &str) {
        let (link, address) = (Node::element("a"), address_of(&self.0));
        link.set("href", &address);
        link.set("download", name);
        link.click();
        spawn(async move {
            sleep(KEPT_MS).await;
            forget(&address);
        });
    }
}
