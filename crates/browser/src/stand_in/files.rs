use std::cell::RefCell;
use std::future::ready;

use super::text::Text;

#[derive(Debug, Clone)]
pub struct File {
    name: String,
    bytes: f64,
    contents: Option<Text>,
}

thread_local! {
    static OFFERED: RefCell<Option<File>> = const { RefCell::new(None) };
    static SAVED: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
}

#[expect(clippy::cast_precision_loss, reason = "no file of a test is that large")]
fn bytes_of(contents: &str) -> f64 {
    contents.len() as f64
}

impl File {
    pub fn new(name: &str, contents: &str) -> Self {
        Self { name: name.into(), bytes: bytes_of(contents), contents: Some(contents.into()) }
    }

    pub fn unreadable(name: &str, bytes: f64) -> Self {
        Self { name: name.into(), bytes, contents: None }
    }

    pub fn name(&self) -> String {
        self.name.clone()
    }

    pub fn bytes(&self) -> f64 {
        self.bytes
    }

    pub async fn read(&self) -> Option<Text> {
        ready(self.contents.clone()).await
    }
}

pub fn offer(file: File) {
    OFFERED.replace(Some(file));
}

pub async fn pick_file(_kinds: &str) -> Option<File> {
    ready(OFFERED.take()).await
}

#[derive(Debug, Clone)]
pub struct Download(String);

impl Download {
    pub fn new(parts: &[Text], _kind: &str) -> Self {
        Self(parts.iter().map(Text::read).collect())
    }

    pub fn bytes(&self) -> f64 {
        bytes_of(&self.0)
    }

    pub fn save_as(&self, name: &str) {
        SAVED.with_borrow_mut(|saved| saved.push((name.into(), self.0.clone())));
    }
}

pub fn saved() -> Vec<(String, String)> {
    SAVED.take()
}
