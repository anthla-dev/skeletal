use common::files::SOURCE;
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{Value, json};
use source::{Diagnostic, Severity, Standard};
use toolchain::CLANGD_FOLDER;

const WARNING: u8 = 2;

pub(super) fn folder() -> String {
    format!("file://{CLANGD_FOLDER}")
}

pub(super) fn file() -> String {
    format!("{}/{SOURCE}", folder())
}

pub(super) fn capabilities() -> Value {
    let formats = ["markdown", "plaintext"];
    json!({
        "textDocument": {
            "synchronization": { "dynamicRegistration": false },
            "completion": {
                "completionItem": { "snippetSupport": true, "documentationFormat": formats },
                "contextSupport": true,
            },
            "hover": { "contentFormat": formats },
            "signatureHelp": {
                "signatureInformation": {
                    "documentationFormat": formats,
                    "parameterInformation": { "labelOffsetSupport": true },
                },
            },
            "definition": { "linkSupport": false },
            "publishDiagnostics": { "versionSupport": true },
        },
    })
}

pub(super) fn database(standard: Standard) -> Value {
    let command = json!({ "workingDirectory": CLANGD_FOLDER, "compilationCommand": toolchain::clangd(standard) });
    json!({ (format!("{CLANGD_FOLDER}/{SOURCE}")): command })
}

pub(super) fn usual_flags(standard: Standard) -> Vec<String> {
    let mut command = toolchain::clangd(standard);
    command.truncate(command.len().saturating_sub(2));
    command.split_off(1)
}

pub(super) fn at(line: u32, column: u32, context: &Value) -> Value {
    let position = json!({ "line": line.saturating_sub(1), "character": column.saturating_sub(1) });
    json!({ "textDocument": { "uri": file() }, "position": position, "context": context })
}

#[derive(Debug, Deserialize)]
pub(super) struct Problem {
    pub(super) message: String,
}

#[derive(Debug, Deserialize)]
pub(super) struct Incoming<'a> {
    #[serde(borrow)]
    pub(super) id: Option<&'a RawValue>,
    pub(super) method: Option<String>,
    #[serde(borrow)]
    pub(super) params: Option<&'a RawValue>,
    pub(super) result: Option<Box<RawValue>>,
    pub(super) error: Option<Problem>,
    pub(super) failed: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Position {
    line: u32,
    character: u32,
}

#[derive(Debug, Deserialize)]
struct Range {
    start: Position,
    end: Position,
}

#[derive(Debug, Deserialize)]
struct Found {
    range: Range,
    severity: Option<u8>,
    message: String,
}

#[derive(Debug, Deserialize)]
pub(super) struct Published {
    pub(super) uri: String,
    pub(super) version: Option<u32>,
    diagnostics: Vec<Found>,
}

impl Published {
    pub(super) fn diagnostics(self) -> Vec<Diagnostic> {
        let shown = self.diagnostics.into_iter().filter(|found| found.severity.is_none_or(|level| level <= WARNING));
        let diagnostics = shown.map(|Found { range: Range { start, end }, severity, message }| Diagnostic {
            file: None,
            line: start.line + 1,
            column: start.character + 1,
            end_line: Some(end.line + 1),
            end_column: Some(end.character + 1),
            severity: if severity == Some(WARNING) { Severity::Warning } else { Severity::Error },
            message,
        });
        diagnostics.collect()
    }
}
