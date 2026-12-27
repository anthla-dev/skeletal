#![allow(clippy::unwrap_used)]

use std::collections::HashSet;
use std::path::Path;

use common::REPOSITORY;
use common::limits::LIMITS;
use judge::{Checker, Verdict};
use terminal::DEFAULT_COMMAND;

const MANUAL: &str = include_str!("../../../docs/manual.md");

fn page() -> String {
    manual::page(MANUAL, "22.0.0").unwrap()
}

fn between<'a>(page: &'a str, before: &str, after: &str) -> Vec<&'a str> {
    page.split(before).skip(1).filter_map(|rest| Some(rest.split_once(after)?.0)).collect()
}

fn section(text: &str) -> Result<String, String> {
    manual::page(&format!("# Title\n\n## Section {{#id tab=Tab}}\n\n{text}\n"), "22.0.0")
}

#[test]
fn no_link_leads_nowhere() {
    let page = page();
    let ids = between(&page, " id=\"", "\"");
    let links = between(&page, " href=\"", "\"");
    let known: HashSet<_> = ids.iter().copied().collect();
    assert_eq!(known.len(), ids.len(), "an id is there twice: {ids:?}");
    let anchors: Vec<_> = links.iter().filter_map(|link| link.strip_prefix('#')).collect();
    assert!(anchors.contains(&"privacy"));
    assert_eq!(anchors.into_iter().filter(|id| !known.contains(id)).collect::<Vec<_>>(), Vec::<&str>::new());
    let on_main = links.iter().filter_map(|link| Some(link.strip_prefix(REPOSITORY)?.split_once("/main/")?.1));
    let paths: Vec<_> = on_main.collect();
    assert!(paths.contains(&"SECURITY.md"));
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert_eq!(paths.into_iter().filter(|path| !root.join(path).exists()).collect::<Vec<_>>(), Vec::<&str>::new());
}

#[test]
fn every_verdict_and_every_way_to_compare_output_is_named() {
    let page = page();
    let labels = Verdict::ALL.map(Verdict::label).into_iter().chain(Checker::ALL.map(Checker::label));
    assert_eq!(labels.filter(|label| !page.contains(label)).collect::<Vec<_>>(), Vec::<&str>::new());
}

#[test]
fn every_flag_of_the_default_command_is_explained() {
    let page = page();
    let explained = between(&page, "<th scope=\"row\">", "</th>").join(" ");
    let flags: Vec<_> = DEFAULT_COMMAND
        .split_whitespace()
        .filter(|word| word.starts_with('-') && *word != "-o")
        .flat_map(|flag| match flag.split_once('=') {
            Some(("-fsanitize", checks)) => checks.split(',').map(|check| format!("-fsanitize={check}")).collect(),
            _ => vec![flag.to_owned()],
        })
        .collect();
    assert!(flags.contains(&"-fsanitize=undefined".to_owned()));
    assert_eq!(flags.into_iter().filter(|flag| !explained.contains(flag)).collect::<Vec<_>>(), Vec::<String>::new());
}

#[test]
fn the_page_says_how_long_the_editor_waits_before_it_checks_the_code() {
    assert!(page().contains("half a second after you stop typing"));
    assert_eq!(LIMITS.check_pause_ms, 500);
}

#[test]
fn what_the_page_cannot_show_is_an_error() {
    assert!(section("Some **bold** text and `code`.").is_ok());
    for text in
        ["<b>HTML</b>", "> a quote", "```rust\ncode\n```", "![caption](no-such-figure)", "### No id", "{nothing}"]
    {
        assert!(section(text).is_err(), "{text}");
    }
}
