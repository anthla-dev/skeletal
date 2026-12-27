use common::files::SOURCE;
use common::limits::LIMITS;
use explorer::{HOST, on_codeforces};
use judge::{Checker, DiffRow, Verdict, compare, window};
use source::Standard;

use crate::html::escape;

const INPUT: &str = "3\n4 7\n10 5\n6 6";
const EXPECTED: &str = "11\n15\n12";
const PRINTED: &str = "11\n5\n12\n";

fn text_box(label: &str, text: &str, more: &str) -> String {
    let (rows, most) = (text.lines().count(), LIMITS.case_chars);
    format!(
        r#"<label class="case-text"><span>{label}</span><textarea spellcheck="false" rows="{rows}"{more} maxlength="{most}">{text}</textarea></label>"#
    )
}

fn cells(number: Option<usize>, text: Option<&str>) -> String {
    let number = number.map_or_default(|number| number.to_string());
    let text = escape(text.unwrap_or_default());
    format!(r#"<span role="cell" class="ln">{number}</span><code role="cell" class="cell">{text}</code>"#)
}

fn row(row: &DiffRow) -> String {
    let differs = if row.differs { " differs" } else { "" };
    let anchor = if row.anchor { " anchor" } else { "" };
    let expected = cells(row.expected_no, row.expected.as_deref());
    let printed = cells(row.actual_no, row.actual.as_deref());
    format!(r#"<div role="row" class="diff-row{differs}{anchor}">{expected}{printed}</div>"#)
}

pub(crate) fn figure(caption: &str) -> String {
    let judged = compare(Checker::Tokens, 0.0, EXPECTED, PRINTED);
    let diff = window(EXPECTED, PRINTED, judged.expected_line, judged.actual_line);
    format!(
        include_str!("wrong_answer.html"),
        verdict = Verdict::WrongAnswer.label(),
        input = text_box("Input", INPUT, ""),
        expected = text_box("Expected output", EXPECTED, r#" placeholder="Leave empty to run without checking""#),
        reason = escape(&judged.message),
        rows = diff.rows.iter().map(row).collect::<String>(),
        expected_lines = diff.expected_lines,
        printed_lines = diff.actual_lines,
        size = PRINTED.len(),
        printed = PRINTED,
        gcc = format_args!("GCC {}", on_codeforces(Standard::Cpp23).version),
        source = SOURCE,
        host = HOST,
        caption = caption,
    )
}
