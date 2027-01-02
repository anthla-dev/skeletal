use common::REPOSITORY;
use judge::Outcome;
use problem::TestCase;
use view::Link;

use crate::{App, views};

fn first_view(clang_version: &str) -> String {
    let app = App::new(Link::default(), clang_version);
    views::app(&app).flag("inert", true).html()
}

pub fn page(clang_version: &str) -> String {
    format!(include_str!("page.html"), repository = REPOSITORY, view = first_view(clang_version))
}

pub fn judged_case(input: &str, expected: &str, outcome: Outcome) -> String {
    views::judged_case(TestCase::new(input.into(), Some(expected.into())), outcome).html()
}
