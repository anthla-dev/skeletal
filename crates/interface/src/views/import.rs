use super::parts::{View, press};
use super::tags::{a, dialog, div, footer, h2, h3, header, input, label, p, section, span, textarea};
use crate::App;
use crate::dialogs::ImportForm;

fn close(app: &mut App) {
    app.dialogs.import = None;
}

fn with_a_bookmark(form: &ImportForm) -> View {
    let bookmark = a()
        .class("bookmark")
        .set("href", form.bookmark.clone())
        .set("title", "Drag this to your bookmarks bar")
        .on("click", |app, event| {
            event.prevent();
            let key = app.platform.modifier_key();
            if let Some(form) = &mut app.dialogs.import {
                form.message = Some(format!(
                    "Drag the link to your bookmarks bar, and click it there while a problem is open. \
                     {key}+Shift+B shows the bar."
                ));
            }
        })
        .with("Import into Skeletal");
    let steps = p().with("Drag ").with(bookmark).with(
        " to your bookmarks bar. Then open a problem on Codeforces and click the bookmark. \
         The problem opens here, in a new tab.",
    );
    section().class("import-way").with(h3().with("With a bookmark")).with(steps)
}

fn by_copying(app: &App, form: &ImportForm) -> View {
    let key = app.platform.modifier_key();
    let area = textarea()
        .set("aria-label", "Text of the problem’s page")
        .set("rows", "5")
        .set("placeholder", "Paste here")
        .value(form.text.clone())
        .on("input", |app, event| {
            if let Some(form) = &mut app.dialogs.import {
                form.text = event.here().value();
                form.message = None;
            }
        })
        .on("paste", |app, event| {
            if app.import_copied(&event.pasted()) {
                event.prevent();
            }
        });
    let keep = app.has_code().then(|| {
        let input = input().set("type", "checkbox").checked(form.keeps_code).on("change", |app, event| {
            if let Some(form) = &mut app.dialogs.import {
                form.keeps_code = event.here().is_checked();
            }
        });
        label().class("import-keep").with(input).with("Keep the code and files I have now")
    });
    section()
        .class("import-way")
        .with(h3().with("By copying the page"))
        .with(p().with(format!("Open the problem, press {key}+A and {key}+C there, and paste it here.")))
        .with(area)
        .with(keep)
}

fn form(app: &App, form: &ImportForm) -> View {
    let import = press("run", |app| {
        if let Some(text) = app.dialogs.import.as_ref().map(|form| form.text.clone()) {
            app.import_copied(&text);
        }
    });
    let actions = footer()
        .class("template-actions")
        .with(span().class("spacer"))
        .with(press("ghost", close).with("Cancel"))
        .with(import.flag("disabled", form.text.is_blank()).with("Import"));
    div()
        .class("template-body")
        .with(
            header()
                .class("settings-head")
                .with(h2().set("id", "import-title").with("Import a problem from Codeforces")),
        )
        .with(p().class("settings-note").with(
            "This brings the name, the limits and the samples, and turns on Test cases to show them. \
             It never brings code, and nothing runs until you press Run.",
        ))
        .with(with_a_bookmark(form))
        .with(by_copying(app, form))
        .with(form.message.clone().map(|message| p().class("template-error").set("role", "alert").with(message)))
        .with(actions)
}

pub(super) fn import_dialog(app: &App) -> View {
    let shown = app.dialogs.import.as_ref();
    dialog()
        .class("template-dialog import-dialog")
        .set("aria-labelledby", "import-title")
        .open(shown.is_some())
        .on("close", |app, _| close(app))
        .with(shown.map(|shown| form(app, shown)))
}
