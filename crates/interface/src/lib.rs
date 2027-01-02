#![forbid(unsafe_code)]

mod actions;
mod app;
mod dialogs;
mod dock;
mod editing;
mod judging;
mod kept;
mod language;
mod layout;
mod page;
mod platform;
mod prefs;
mod run;
mod shared;
mod tabs;
mod terminal;
mod typing;
mod views;
mod words;
mod work;

use std::rc::Rc;

use browser::Node;
use view::Page;

pub use app::App;
pub use page::{judged_case, page};
pub use views::ICONS;

pub fn start(root: &Node, clang_version: &str) -> Rc<Page<App>> {
    Page::start(root, |link| App::new(link, clang_version))
}

pub fn start_again(root: &Node, clang_version: &str, message: String) -> Rc<Page<App>> {
    Page::start(root, |link| App::broken(link, clang_version, message))
}
