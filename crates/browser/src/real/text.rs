use js_sys::{JsString, RegExp, Uint8Array};

#[derive(Debug, Clone)]
pub struct Text(pub(super) JsString);

impl From<&str> for Text {
    fn from(text: &str) -> Self {
        Self(text.into())
    }
}

impl From<JsString> for Text {
    fn from(text: JsString) -> Self {
        Self(text)
    }
}

impl Text {
    pub fn is_blank(&self) -> bool {
        self.0.trim().length() == 0
    }

    pub fn as_file(&self) -> Self {
        let text = self.0.replace_by_pattern(&RegExp::new("\r\n", "g"), "\n");
        let is_whole = text.length() == 0 || text.ends_with("\n", text.length().cast_signed());
        Self(if is_whole { text } else { text.concat(&"\n".into()) })
    }

    pub fn read(&self) -> String {
        String::from(&self.0)
    }
}

#[derive(Debug, Clone)]
pub struct Bytes(pub(super) Uint8Array);

impl From<&[u8]> for Bytes {
    fn from(bytes: &[u8]) -> Self {
        Self(bytes.into())
    }
}

impl Default for Bytes {
    fn default() -> Self {
        Self::from([].as_slice())
    }
}

impl Bytes {
    pub fn first(&self, most: u32) -> Vec<u8> {
        self.0.subarray(0, most).to_vec()
    }
}
