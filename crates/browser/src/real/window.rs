use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = alert)]
    pub fn say(message: &str);
    #[wasm_bindgen(js_name = confirm)]
    pub fn ask(question: &str) -> bool;

    type Window;
    #[wasm_bindgen(thread_local_v2, js_name = window)]
    static WINDOW: Window;
    #[wasm_bindgen(method, getter, js_name = innerWidth)]
    fn inner_width(this: &Window) -> f64;
    #[wasm_bindgen(method, getter, js_name = innerHeight)]
    fn inner_height(this: &Window) -> f64;

    type Location;
    #[wasm_bindgen(thread_local_v2, js_name = location)]
    static LOCATION: Location;
    #[wasm_bindgen(method, getter)]
    fn origin(this: &Location) -> String;
    #[wasm_bindgen(method, getter)]
    fn pathname(this: &Location) -> String;
    #[wasm_bindgen(method, getter)]
    fn search(this: &Location) -> String;
    #[wasm_bindgen(method, getter)]
    fn hash(this: &Location) -> String;
    #[wasm_bindgen(js_namespace = history, js_name = replaceState)]
    fn replace_state(state: &JsValue, unused: &str, address: &str);

    type Navigator;
    #[wasm_bindgen(thread_local_v2, js_name = navigator)]
    static NAVIGATOR: Navigator;
    #[wasm_bindgen(method, getter, js_name = userAgentData)]
    fn agent(this: &Navigator) -> Option<Agent>;
    #[wasm_bindgen(method, getter)]
    fn platform(this: &Navigator) -> Option<String>;
    type Agent;
    #[wasm_bindgen(method, getter)]
    fn platform(this: &Agent) -> Option<String>;
}

pub fn window_size() -> (f64, f64) {
    WINDOW.with(|window| (window.inner_width(), window.inner_height()))
}

pub fn origin() -> String {
    LOCATION.with(Location::origin)
}

pub fn address_hash() -> String {
    LOCATION.with(Location::hash)
}

pub fn forget_address_hash() {
    let address = LOCATION.with(|location| location.pathname() + &location.search());
    replace_state(&JsValue::NULL, "", &address);
}

pub fn platform() -> String {
    NAVIGATOR.with(|navigator| {
        let named = navigator.agent().and_then(|agent| agent.platform());
        named.or_else(|| navigator.platform()).unwrap_or_default()
    })
}
