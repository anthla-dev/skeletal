use serde::{Deserialize, Serialize};
use services::{Question, source_uri};

const KINDS: [&str; 25] = [
    "Text",
    "Method",
    "Function",
    "Constructor",
    "Field",
    "Variable",
    "Class",
    "Interface",
    "Module",
    "Property",
    "Unit",
    "Value",
    "Enum",
    "Keyword",
    "Snippet",
    "Color",
    "File",
    "Reference",
    "Folder",
    "EnumMember",
    "Constant",
    "Struct",
    "Event",
    "Operator",
    "TypeParameter",
];
const SNIPPET: u8 = 2;

#[derive(Deserialize)]
struct Position {
    line: u32,
    character: u32,
}

#[derive(Deserialize)]
struct Range {
    start: Position,
    end: Position,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Lines {
    start_line_number: u32,
    start_column: u32,
    end_line_number: u32,
    end_column: u32,
}

impl From<Range> for Lines {
    fn from(Range { start, end }: Range) -> Self {
        Self {
            start_line_number: start.line + 1,
            start_column: start.character + 1,
            end_line_number: end.line + 1,
            end_column: end.character + 1,
        }
    }
}

#[derive(Deserialize, Serialize)]
struct Markdown {
    value: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Edit {
    new_text: String,
    range: Range,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Item {
    label: String,
    kind: Option<usize>,
    detail: Option<String>,
    documentation: Option<Markdown>,
    sort_text: Option<String>,
    filter_text: Option<String>,
    insert_text_format: Option<u8>,
    text_edit: Edit,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Items {
    is_incomplete: bool,
    items: Vec<Item>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Suggestion {
    label: String,
    kind: &'static str,
    is_snippet: bool,
    insert_text: String,
    range: Lines,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    documentation: Option<Markdown>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sort_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    filter_text: Option<String>,
}

#[derive(Serialize)]
struct Suggestions {
    incomplete: bool,
    suggestions: Vec<Suggestion>,
}

#[derive(Deserialize)]
struct Hover {
    contents: Markdown,
    range: Option<Range>,
}

#[derive(Serialize)]
struct Shown {
    contents: [Markdown; 1],
    #[serde(skip_serializing_if = "Option::is_none")]
    range: Option<Lines>,
}

#[derive(Deserialize)]
struct Location {
    uri: String,
    range: Range,
}

fn suggestion(item: Item) -> Suggestion {
    let kind = item.kind.and_then(|kind| KINDS.get(kind.checked_sub(1)?)).copied();
    Suggestion {
        label: item.label.trim().into(),
        kind: kind.unwrap_or("Text"),
        is_snippet: item.insert_text_format == Some(SNIPPET),
        insert_text: item.text_edit.new_text,
        range: item.text_edit.range.into(),
        detail: item.detail,
        documentation: item.documentation,
        sort_text: item.sort_text,
        filter_text: item.filter_text,
    }
}

fn suggestions(Items { is_incomplete, items }: Items) -> Suggestions {
    Suggestions { incomplete: is_incomplete, suggestions: items.into_iter().map(suggestion).collect() }
}

fn hover(Hover { contents, range }: Hover) -> Shown {
    Shown { contents: [contents], range: range.map(Into::into) }
}

fn definitions(found: Vec<Location>) -> Vec<Lines> {
    let here = source_uri();
    found.into_iter().filter(|location| location.uri == here).map(|location| location.range.into()).collect()
}

pub(crate) fn for_monaco(question: &Question, answer: &str) -> Option<String> {
    fn change<'a, T: Deserialize<'a>, U: Serialize>(answer: &'a str, act: fn(T) -> U) -> Option<String> {
        serde_json::to_string(&act(serde_json::from_str(answer).ok()?)).ok()
    }
    match question {
        Question::Completion { .. } => change(answer, suggestions),
        Question::Hover => change(answer, hover),
        Question::SignatureHelp => Some(answer.into()),
        Question::Definition => change(answer, definitions),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn asked(question: &Question, answer: &Value) -> Option<Value> {
        let shown = for_monaco(question, &answer.to_string())?;
        Some(serde_json::from_str(&shown).unwrap())
    }

    fn range(line: u32, from: u32, to: u32) -> Value {
        json!({ "start": { "line": line, "character": from }, "end": { "line": line, "character": to } })
    }

    fn lines(line: u32, from: u32, to: u32) -> Value {
        json!({ "startLineNumber": line, "startColumn": from, "endLineNumber": line, "endColumn": to })
    }

    #[test]
    fn completions_keep_what_monaco_can_show_and_name_their_kind() {
        let method = json!({
            "label": " push_back(value)", "kind": 2, "detail": "void", "insertTextFormat": 2, "sortText": "a",
            "filterText": "push_back", "insertText": "push_back(${1:value})", "score": 1.5,
            "documentation": { "kind": "markdown", "value": "adds" },
            "textEdit": { "newText": "push_back(${1:value})", "range": range(4, 2, 6) },
        });
        let word = json!({ "label": "int", "kind": 99, "textEdit": { "newText": "int", "range": range(0, 0, 1) } });
        let answer = json!({ "isIncomplete": true, "items": [method, word] });
        let question = Question::Completion { trigger: None };
        let shown = asked(&question, &answer).unwrap();
        assert_eq!(shown["incomplete"], true);
        assert_eq!(
            shown["suggestions"],
            json!([
                {
                    "label": "push_back(value)", "kind": "Method", "isSnippet": true, "detail": "void", "sortText": "a",
                    "filterText": "push_back", "documentation": { "value": "adds" },
                    "insertText": "push_back(${1:value})", "range": lines(5, 3, 7),
                },
                { "label": "int", "kind": "Text", "isSnippet": false, "insertText": "int", "range": lines(1, 1, 2) },
            ])
        );
        assert_eq!(asked(&question, &Value::Null), None);
    }

    #[test]
    fn a_hover_says_where_it_belongs_if_clangd_does() {
        let contents = json!({ "kind": "markdown", "value": "**int**" });
        let hover = json!({ "contents": contents, "range": range(1, 0, 3) });
        let shown = json!({ "contents": [{ "value": "**int**" }], "range": lines(2, 1, 4) });
        assert_eq!(asked(&Question::Hover, &hover), Some(shown));
        let of_an_include = json!({ "contents": contents });
        assert_eq!(asked(&Question::Hover, &of_an_include), Some(json!({ "contents": [{ "value": "**int**" }] })));
        assert_eq!(asked(&Question::Hover, &Value::Null), None);
    }

    #[test]
    fn only_definitions_in_the_solution_can_be_opened() {
        let place = |uri: &str| json!({ "uri": uri, "range": range(2, 4, 9) });
        let here = place(&source_uri());
        let elsewhere = place("file:///usr/include/vector");
        let shown = Some(json!([lines(3, 5, 10)]));
        assert_eq!(asked(&Question::Definition, &json!([elsewhere, here])), shown);
        assert_eq!(asked(&Question::Definition, &json!([])), Some(json!([])));
    }
}
