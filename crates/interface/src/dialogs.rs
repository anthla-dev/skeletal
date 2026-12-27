use browser::{Text, bookmark, origin};
use statement::LINK_START;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NumberName {
    Time,
    Memory,
    Tolerance,
    FontSize,
}

#[derive(Debug, Default)]
pub(crate) struct Settings {
    pub(crate) typed: Option<(NumberName, Text)>,
}

#[derive(Debug)]
pub(crate) struct ImportForm {
    pub(crate) text: Text,
    pub(crate) message: Option<String>,
    pub(crate) keeps_code: bool,
    pub(crate) bookmark: String,
}

impl ImportForm {
    pub(crate) fn new(keeps_code: bool) -> Self {
        let link = format!("{}/{LINK_START}", origin());
        Self { text: Text::default(), message: None, keeps_code, bookmark: bookmark(&link) }
    }
}

#[derive(Debug)]
pub(crate) struct TemplateForm {
    pub(crate) draft: Text,
}

#[derive(Debug, Default)]
pub(crate) struct Dialogs {
    pub(crate) settings: Option<Settings>,
    pub(crate) import: Option<ImportForm>,
    pub(crate) template: Option<TemplateForm>,
}

impl Dialogs {
    pub(crate) fn is_any_open(&self) -> bool {
        self.settings.is_some() || self.import.is_some() || self.template.is_some()
    }
}
