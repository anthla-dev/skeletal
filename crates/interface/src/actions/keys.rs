use browser::Event;

use crate::App;
use crate::layout::Panel;
use crate::run::Scope;
use crate::terminal::Wish;

impl App {
    pub(crate) fn hear_key(&mut self, event: &Event) {
        let held = event.held();
        let has_terminal = self.dock.has(Panel::Terminal);
        if self.dialogs.is_any_open() || !(held.ctrl || held.meta) {
            return;
        }
        if held.ctrl && !held.meta && !held.alt && event.code() == "Backquote" {
            if has_terminal {
                event.prevent();
                self.toggle_terminal();
            }
            return;
        }
        match (&*event.key().to_lowercase(), held.shift) {
            ("enter", false) => self.run_cases(Scope::All),
            ("enter", true) => self.run_cases(Scope::Failing),
            ("s", _) => return self.hear_save_key(event),
            ("o", false) => self.pick_problem(),
            ("b", true) if has_terminal => self.show_terminal(Wish::Compile),
            _ => return,
        }
        event.prevent();
    }

    pub(crate) fn hear_save_key(&mut self, event: &Event) {
        let held = event.held();
        if !(held.ctrl || held.meta) || !event.key().eq_ignore_ascii_case("s") {
            return;
        }
        event.prevent();
        if held.shift {
            self.download_problem();
        } else {
            self.download_code();
        }
    }
}
