use browser::{Task, Text, ask, sleep};

use crate::App;
use crate::app::Wanted;
use crate::dock::Menu;
use crate::layout::Panel;
use crate::prefs::Prefs;
use crate::terminal::Wish;

impl App {
    pub(crate) fn show_panel(&mut self, panel: Panel) {
        if panel == Panel::Terminal {
            self.show_terminal(Wish::Look);
        } else {
            self.dock.show(panel);
        }
    }

    pub(crate) fn start_drag(&mut self, panel: Panel) {
        let link = self.link.clone();
        self.dock.menu = None;
        self.dock.dragged = Some(panel);
        self.dock.starts_drag = Some(Task::start(async move {
            sleep(0.0).await;
            link.update(|app| app.dock.shows_drag = true);
        }));
    }

    pub(crate) fn open_menu(&mut self, panel: Panel, position: (f64, f64)) {
        self.dock.menu = Some(Menu { panel, position });
        self.wanted = Some(Wanted::Menu);
    }

    pub(crate) fn show_terminal(&mut self, wish: Wish) {
        if self.dock.show(Panel::Terminal) {
            self.terminal.wish = Some(wish);
        }
    }

    pub(crate) fn toggle_terminal(&mut self) {
        if self.dock.layout.shows(Panel::Terminal) {
            let edge = self.dock.layout.edge_of(Panel::Terminal);
            self.dock.toggle(edge);
            self.editing.wants_focus = true;
        } else {
            self.show_terminal(Wish::Look);
        }
    }

    fn follow_panels(&self) {
        if !self.dock.has(Panel::Cases) {
            self.judging.stop();
        }
        if !self.dock.has(Panel::Terminal) {
            self.terminal.stop();
        }
    }

    pub(crate) fn turn_panel(&mut self, panel: Panel, is_on: bool) {
        self.dock.turn(panel, is_on);
        self.follow_panels();
    }

    pub(crate) fn reset_panels(&mut self) {
        self.dock.reset();
        self.follow_panels();
    }

    pub(crate) fn set_prefs(&mut self, change: impl FnOnce(&mut Prefs)) {
        let before = self.prefs.starting_code();
        change(&mut self.prefs);
        let after = self.prefs.starting_code();
        if after != before && self.problem().source == Text::from(&*before) {
            self.edit(|problem| problem.source = Text::from(&*after));
            self.start_where_the_code_goes();
        }
    }

    pub(crate) fn first_prefs(&self) -> Prefs {
        Prefs::new(self.platform.font_size())
    }

    pub(crate) fn reset_prefs(&mut self) {
        let has_command = self.prefs.compile_command.as_deref().is_some_and(|command| !command.trim().is_empty());
        let custom = match (self.prefs.template.is_some(), has_command) {
            (true, true) => "template and g++ command",
            (true, false) => "template",
            (false, true) => "g++ command",
            (false, false) => "",
        };
        if custom.is_empty() || ask(&format!("Reset the editor settings? This discards your custom {custom}.")) {
            let first = self.first_prefs();
            self.set_prefs(|prefs| *prefs = first);
        }
    }
}
