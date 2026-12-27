use common::files::{INTERACTOR, SOURCE};

type Point = (f64, f64);

fn program((x, y): Point, name: &str, detail: &str) -> String {
    format!(
        r#"<g transform="translate({x} {y})"><rect width="136" height="48" rx="4" /><text class="name" x="68" y="20">{name}</text><text class="detail" x="68" y="37">{detail}</text></g>
"#
    )
}

fn arrow((x1, y1): Point, (x2, y2): Point) -> String {
    let degrees = (y2 - y1).atan2(x2 - x1).to_degrees();
    format!(
        r#"<path d="M{x1} {y1}L{x2} {y2}" /><path class="head" d="M1 0L-7 4V-4Z" transform="translate({x2} {y2}) rotate({degrees:.2})" />
"#
    )
}

fn text(class: &str, (x, y): Point, text: &str) -> String {
    format!("<text class=\"{class}\" x=\"{x}\" y=\"{y}\">{text}</text>\n")
}

fn wide() -> String {
    [
        program((1.0, 1.0), "input.txt", "the case’s input"),
        program((1.0, 91.0), "answer.txt", "your answer, if any"),
        program((240.0, 46.0), INTERACTOR, "the judge"),
        program((583.0, 46.0), SOURCE, "your solution"),
        arrow((137.0, 25.0), (234.0, 60.0)),
        arrow((137.0, 115.0), (234.0, 80.0)),
        arrow((376.0, 60.0), (577.0, 60.0)),
        arrow((583.0, 80.0), (382.0, 80.0)),
        text("middle", (480.0, 52.0), "its cout, your cin"),
        text("middle", (480.0, 98.0), "your cout, its cin"),
        text("middle", (308.0, 116.0), "exits with 0 to accept,"),
        text("middle", (308.0, 133.0), "1 or 2 to reject"),
    ]
    .concat()
}

fn tall() -> String {
    [
        program((1.0, 1.0), "input.txt", "the case’s input"),
        program((183.0, 1.0), "answer.txt", "your answer, if any"),
        program((92.0, 87.0), INTERACTOR, "the judge"),
        program((92.0, 211.0), SOURCE, "your solution"),
        arrow((100.0, 49.0), (136.0, 81.0)),
        arrow((220.0, 49.0), (184.0, 81.0)),
        arrow((150.0, 135.0), (150.0, 205.0)),
        arrow((170.0, 211.0), (170.0, 141.0)),
        text("end", (140.0, 177.0), "its cout, your cin"),
        text("start", (180.0, 177.0), "your cout, its cin"),
        text("middle", (160.0, 284.0), &format!("{INTERACTOR} exits with 0 to accept,")),
        text("middle", (160.0, 301.0), "1 or 2 to reject"),
    ]
    .concat()
}

pub(crate) fn diagram(label: &str) -> String {
    let (wide, tall) = (wide(), tall());
    format!(
        r#"<div class="docs-diagram">
<svg class="wide" viewBox="0 0 720 140" role="img" aria-label="{label}">
{wide}</svg>
<svg class="tall" viewBox="0 0 320 308" role="img" aria-label="{label}">
{tall}</svg>
</div>
"#
    )
}
