use browser::Text;
use common::limits::LIMITS;
use problem::download_name;
use source::Standard;

use super::parts::{Icon, View, icon, press};
use super::tags::{a, div, h1, header, input, option, select};
use crate::App;
use crate::dialogs::Settings;
use crate::words::standard;

fn standards(app: &App) -> View {
    let options =
        [Standard::Cpp23, Standard::Cpp20].map(|known| option().set("value", known.name()).with(standard(known)));
    select()
        .class("std")
        .set("aria-label", "C++ standard")
        .set("title", format!("Compiled by {} in your browser", app.compiler))
        .value(app.problem().std.name().into())
        .on("change", |app, event| {
            let chosen = event.here().value();
            let known = Standard::ALL.into_iter().find(|known| chosen == Text::from(known.name()));
            if let Some(std) = known {
                app.edit(|problem| problem.std = std);
            }
        })
        .with(options.into_iter().collect::<Vec<_>>())
}

fn name(app: &App) -> View {
    input()
        .class("name")
        .set("aria-label", "Problem name")
        .set("placeholder", "Untitled problem")
        .set("maxlength", LIMITS.name_chars)
        .value(Text::from(&*app.problem().name))
        .on("input", |app, event| {
            let name = event.here().value().first_units(LIMITS.name_chars as usize).read();
            app.edit(|problem| problem.name = name);
        })
}

pub(super) fn title_bar(app: &App) -> View {
    let undo = app.work.previous.as_ref().map(|_| {
        press("tb-button", App::bring_back_previous)
            .set("title", format!("Bring back {}", app.work.previous_name()))
            .with(icon(Icon::Discard))
            .with("Undo")
    });
    let download = format!("Downloads {} ({}+S)", download_name(&app.problem().name), app.platform.modifier_key());
    let work = div()
        .class("title-group")
        .with(
            press("tb-button", App::new_problem)
                .set("title", "Start a new problem. Undo brings this one back")
                .with(icon(Icon::NewFile))
                .with("New problem"),
        )
        .with(undo)
        .with(
            press("tb-button", App::open_import)
                .set("title", "Bring in a problem’s name, limits and samples from Codeforces")
                .with(icon(Icon::CloudDownload))
                .with("Import"),
        )
        .with(standards(app))
        .with(name(app));
    let page = div()
        .class("title-group")
        .with(
            press("tb-button", |app| app.download_code())
                .set("title", download)
                .with(icon(Icon::DesktopDownload))
                .with("Download .cpp"),
        )
        .with(
            a().class("tb-button")
                .set("href", "/docs")
                .set("target", "skeletal-docs")
                .set("title", "Open the documentation")
                .with(icon(Icon::Book))
                .with("Docs"),
        )
        .with(
            press("tb-button", |app| app.dialogs.settings = Some(Settings::default()))
                .with(icon(Icon::Gear))
                .with("Settings"),
        );
    header().class("titlebar").with(h1().class("unseen").with("Skeletal")).with(work).with(page)
}
