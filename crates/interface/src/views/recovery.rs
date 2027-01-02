use common::REPOSITORY;

use super::guard;
use super::parts::{Icon, View, icon, press};
use super::tags::{a, div, h1, main, p, pre};
use crate::App;
use crate::app::Wanted;

pub(crate) fn recovery(app: &App, message: &str) -> View {
    let alert = div()
        .set("role", "alert")
        .with(h1().with("Something on this page broke"))
        .with(p().with("Your code, cases and files are still here. Download the problem first, then try again."));
    let actions = div()
        .class("recovery-actions")
        .with(
            press("run", |app| app.download_problem())
                .focus(app.wants(&Wanted::Rescue))
                .with(icon(Icon::Save))
                .with("Download problem"),
        )
        .with(press("ghost", |app| app.download_code()).with("Download .cpp"))
        .with(press("ghost", App::try_again).with("Try again"));
    let advice = format!(
        "Trying again keeps your work and your settings. It clears the verdicts, closes the extra tabs and puts the \
         panels back where they started. If this screen comes back every time, reload the page, which clears \
         everything, and open the file you downloaded with {}+O.",
        app.platform.modifier_key()
    );
    let report = a()
        .set("href", format!("{REPOSITORY}/issues"))
        .set("target", "_blank")
        .set("rel", "noreferrer")
        .with("Report it on GitHub");
    main()
        .key("recovery")
        .class("recovery")
        .on_page("keydown", App::hear_save_key)
        .on_page("beforeunload", guard)
        .with(alert)
        .with(actions)
        .with(p().with(advice))
        .with(p().with(report).with(" with this message, so that it can be fixed:"))
        .with(pre().with(message.to_owned()))
}
