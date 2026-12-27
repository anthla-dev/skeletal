use browser::Text;
use common::limits::LIMITS;

use super::parts::{View, press};
use super::tags::{dialog, div, footer, h2, header, p, span};
use crate::App;
use crate::dialogs::TemplateForm;
use crate::prefs::default_template;
use crate::words::count;

fn close(app: &mut App) {
    app.dialogs.template = None;
}

fn form(app: &App, TemplateForm { draft }: &TemplateForm) -> View {
    let is_default = *draft == Text::from(&*default_template(app.prefs.tab_size));
    let (size, most) = (draft.units(), LIMITS.template_chars as usize);
    let too_long = (size > most).then(|| {
        let (size, most) = (count(size), count(most));
        let words = format!("The template is {size} characters. Shorten it to {most} or fewer to use it.");
        p().class("template-error").set("role", "alert").with(words)
    });
    let actions = footer()
        .class("template-actions")
        .with(press("ghost", App::restore_template).flag("disabled", is_default).with("Restore default"))
        .with(span().class("spacer"))
        .with(press("ghost", close).with("Cancel"))
        .with(press("run", App::use_template).flag("disabled", too_long.is_some()).with("Use template"));
    div()
        .class("template-body")
        .with(header().class("settings-head").with(h2().set("id", "template-title").with("Starting template")))
        .with(p().class("settings-note").with("New problems start with this code until you close or reload the page."))
        .with(div().class("template-editor").hold(&app.editing.template_host))
        .with(too_long)
        .with(actions)
}

pub(super) fn template_dialog(app: &App) -> View {
    let shown = app.dialogs.template.as_ref();
    dialog()
        .class("template-dialog")
        .set("aria-labelledby", "template-title")
        .open(shown.is_some())
        .on("close", |app, _| close(app))
        .with(shown.map(|shown| form(app, shown)))
}
