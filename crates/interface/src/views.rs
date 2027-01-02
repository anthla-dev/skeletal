mod area;
mod case_text;
mod cases;
mod editor;
mod files;
mod import;
mod output;
mod parts;
mod recovery;
mod results;
mod settings;
mod tags;
mod template;
mod title_bar;
mod workbench;

use view::Element;

use crate::App;
use crate::layout::Edge;
use parts::classes;
use tags::div;

pub(crate) use cases::judged_case;
pub use parts::ICONS;
pub(crate) use recovery::recovery;

fn guard(app: &mut App, event: &browser::Event) {
    if app.would_lose_work() {
        event.prevent();
    }
}

pub(crate) fn app(app: &App) -> Element<App> {
    let resized = app.dock.resizing.map(|resizing| resizing.edge);
    let class = classes(
        "app",
        &[
            ("resizing-rows", resized == Some(Edge::Bottom)),
            ("resizing-cols", resized.is_some_and(|edge| edge != Edge::Bottom)),
        ],
    );
    div()
        .key("app")
        .class(class)
        .on_page("keydown", App::hear_key)
        .on_page("resize", |app, _| app.dock.window = browser::window_size())
        .on_page("beforeunload", guard)
        .with(title_bar::title_bar(app))
        .with(workbench::workbench(app))
        .with(import::import_dialog(app))
        .with(settings::settings_dialog(app))
        .with(template::template_dialog(app))
}
