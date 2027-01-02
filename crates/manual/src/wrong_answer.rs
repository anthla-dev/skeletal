use judge::{Checker, Outcome, Verdict, compare, window};

const INPUT: &str = "3\n4 7\n10 5\n6 6";
const EXPECTED: &str = "11\n15\n12";
const PRINTED: &str = "11\n5\n12\n";

pub(crate) fn figure(caption: &str) -> String {
    let judged = compare(Checker::Tokens, 0.0, EXPECTED, PRINTED);
    let outcome = Outcome {
        time_ms: Some(15.0),
        memory_kb: Some(1843.0),
        stdout: Some(PRINTED.into()),
        stdout_bytes: Some(PRINTED.len()),
        diff: Some(window(EXPECTED, PRINTED, judged.expected_line, judged.actual_line)),
        ..Outcome::only(Verdict::WrongAnswer, judged.message)
    };
    let case = interface::judged_case(INPUT, EXPECTED, outcome);
    format!(
        r#"<figure class="docs-specimen">
<div inert>{case}</div>
<figcaption>{caption}</figcaption>
</figure>
"#
    )
}
