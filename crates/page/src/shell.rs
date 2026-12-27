use explorer::Reply;
use services::ask_explorer;
use terminal::Host;
use wasm_bindgen::prelude::*;

use crate::script::OrReport;

#[wasm_bindgen(typescript_custom_section)]
const HOST: &str = "export interface ShellHost {
  write: (text: string) => void;
  clearScreen: () => void;
  columns: () => number;
  source: () => string;
  file: (name: string) => string | undefined;
  fileNames: () => string[];
  allowsName: (name: string) => boolean;
  isCode: (name: string) => boolean;
  roomFor: (name: string) => number;
  setFile: (name: string, text: string) => void;
  removeFile: (name: string) => void;
  openFile: (name: string) => void;
  compileCommand: () => string;
}
";

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(typescript_type = "ShellHost")]
    pub type ShellHost;
    #[wasm_bindgen(method, catch)]
    fn write(this: &ShellHost, text: &str) -> Result<(), JsValue>;
    #[wasm_bindgen(method, catch, js_name = clearScreen)]
    fn clear_screen(this: &ShellHost) -> Result<(), JsValue>;
    #[wasm_bindgen(method, catch)]
    fn columns(this: &ShellHost) -> Result<usize, JsValue>;
    #[wasm_bindgen(method, catch)]
    fn source(this: &ShellHost) -> Result<String, JsValue>;
    #[wasm_bindgen(method, catch)]
    fn file(this: &ShellHost, name: &str) -> Result<Option<String>, JsValue>;
    #[wasm_bindgen(method, catch, js_name = fileNames)]
    fn file_names(this: &ShellHost) -> Result<Vec<String>, JsValue>;
    #[wasm_bindgen(method, catch, js_name = allowsName)]
    fn allows_name(this: &ShellHost, name: &str) -> Result<bool, JsValue>;
    #[wasm_bindgen(method, catch, js_name = isCode)]
    fn is_code(this: &ShellHost, name: &str) -> Result<bool, JsValue>;
    #[wasm_bindgen(method, catch, js_name = roomFor)]
    fn room_for(this: &ShellHost, name: &str) -> Result<usize, JsValue>;
    #[wasm_bindgen(method, catch, js_name = setFile)]
    fn set_file(this: &ShellHost, name: &str, text: &str) -> Result<(), JsValue>;
    #[wasm_bindgen(method, catch, js_name = removeFile)]
    fn remove_file(this: &ShellHost, name: &str) -> Result<(), JsValue>;
    #[wasm_bindgen(method, catch, js_name = openFile)]
    fn open_file(this: &ShellHost, name: &str) -> Result<(), JsValue>;
    #[wasm_bindgen(method, catch, js_name = compileCommand)]
    fn compile_command(this: &ShellHost) -> Result<String, JsValue>;
}

struct Page(ShellHost);

impl Host for Page {
    fn write(&self, text: &str) {
        self.0.write(text).or_report();
    }

    fn clear_screen(&self) {
        self.0.clear_screen().or_report();
    }

    fn columns(&self) -> usize {
        self.0.columns().or_report().unwrap_or_default()
    }

    fn source(&self) -> String {
        self.0.source().or_report().unwrap_or_default()
    }

    fn file(&self, name: &str) -> Option<String> {
        self.0.file(name).or_report().flatten()
    }

    fn file_names(&self) -> Vec<String> {
        self.0.file_names().or_report().unwrap_or_default()
    }

    fn allows_name(&self, name: &str) -> bool {
        self.0.allows_name(name).or_report().unwrap_or_default()
    }

    fn is_code(&self, name: &str) -> bool {
        self.0.is_code(name).or_report().unwrap_or_default()
    }

    fn room_for(&self, name: &str) -> usize {
        self.0.room_for(name).or_report().unwrap_or_default()
    }

    fn set_file(&self, name: &str, text: &str) {
        self.0.set_file(name, text).or_report();
    }

    fn remove_file(&self, name: &str) {
        self.0.remove_file(name).or_report();
    }

    fn open_file(&self, name: &str) {
        self.0.open_file(name).or_report();
    }

    fn compile_command(&self) -> String {
        self.0.compile_command().or_report().unwrap_or_default()
    }

    fn ask(&self, compiler: &str, body: &str) -> impl Future<Output = Reply> + use<> {
        let (compiler, body) = (compiler.to_owned(), body.to_owned());
        async move { ask_explorer(&compiler, &body).await }
    }
}

#[wasm_bindgen]
pub struct Shell(terminal::Shell);

#[wasm_bindgen]
impl Shell {
    #[wasm_bindgen(constructor)]
    pub fn new(host: ShellHost, modifier_key: String) -> Self {
        Self(terminal::Shell::start(Page(host), modifier_key))
    }

    pub fn receive(&self, data: &str) {
        self.0.receive(data);
    }

    #[wasm_bindgen(js_name = typeCompileCommand)]
    pub fn type_compile_command(&self) {
        self.0.type_compile_command();
    }

    #[wasm_bindgen(js_name = typeTestCommand)]
    pub fn type_test_command(&self) {
        self.0.type_test_command();
    }

    pub fn clear(&self) {
        self.0.clear();
    }

    pub fn stop(&self) {
        self.0.stop();
    }

    #[wasm_bindgen(js_name = newProblem)]
    pub fn new_problem(&self) {
        self.0.new_problem();
    }
}
