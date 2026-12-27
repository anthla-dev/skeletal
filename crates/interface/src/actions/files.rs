use browser::{Text, ask, say};
use common::files::{CHECKER, CHECKER_EXAMPLE, INTERACTOR, INTERACTOR_EXAMPLE};
use common::limits::LIMITS;
use common::text::trim;
use judge::Checker;
use problem::Tab;

use crate::App;
use crate::app::{Renaming, Wanted};
use crate::prefs::indent;

pub(crate) struct Example {
    pub(crate) name: &'static str,
    contents: &'static str,
}

impl App {
    pub(crate) fn can_make_a_file(&self) -> bool {
        self.problem().files.len() < LIMITS.max_files as usize
    }

    pub(crate) fn open_tab(&mut self, tab: Tab) {
        self.show_tab(tab);
        self.editing.wants_focus = true;
    }

    pub(crate) fn make_file(&mut self) {
        if self.can_make_a_file() {
            let name = self.problem().files.next_input_name();
            self.edit(|problem| problem.files.set(&name, &Text::default()));
            self.open_tab(Tab::File(name));
        }
    }

    pub(crate) fn start_renaming(&mut self, name: &str, is_in_a_tab: bool) {
        self.renaming = Some(Renaming { name: name.into(), typed: name.into(), is_in_a_tab });
        self.wanted = Some(Wanted::NewName);
    }

    pub(crate) fn complaint(&self, Renaming { name, typed, .. }: &Renaming) -> Option<String> {
        self.problem().files.complaint(trim(typed), Some(name))
    }

    pub(crate) fn finish_renaming(&mut self) {
        let Some(renaming) = self.renaming.take() else { return };
        let (from, to) = (&*renaming.name, trim(&renaming.typed));
        if from != to && self.complaint(&renaming).is_none() {
            self.tabs = self.shown_tabs();
            self.edit(|problem| problem.files.rename(from, to));
            self.tabs.rename(from, to);
        }
    }

    pub(crate) fn delete_file(&mut self, name: &str) {
        let Some(text) = self.problem().files.get(name) else { return };
        if !text.is_blank() && !ask(&format!("Delete {name}? It can't be brought back.")) {
            return;
        }
        self.tabs = self.shown_tabs();
        self.edit(|problem| problem.files.remove(name));
        self.tabs.close(&Tab::File(name.into()));
    }

    pub(crate) fn close_tab(&mut self, tab: &Tab) {
        match tab {
            Tab::Source => {}
            Tab::File(name) => self.delete_file(name),
            Tab::Case(..) => {
                self.tabs = self.shown_tabs();
                self.tabs.close(tab);
            }
        }
    }

    pub(crate) fn jump_to(&mut self, file: Option<&str>, line: u32) {
        let tab = file.map_or(Tab::Source, Tab::named);
        if self.problem().has(&tab) {
            self.show_tab(tab);
            self.editing.reveal = Some((line, 1));
        }
    }

    pub(crate) fn missing_example(&self) -> Option<Example> {
        let (name, contents) = match self.problem().settings.checker {
            Checker::Interactive => (INTERACTOR, INTERACTOR_EXAMPLE),
            Checker::Custom => (CHECKER, CHECKER_EXAMPLE),
            _ => return None,
        };
        (!self.problem().files.has(name)).then_some(Example { name, contents })
    }

    pub(crate) fn make_example(&mut self) {
        let Some(Example { name, contents }) = self.missing_example() else { return };
        if !self.can_make_a_file() {
            say(&format!("A problem can have at most {} files. Delete one first.", LIMITS.max_files));
            return;
        }
        let contents = indent(contents, self.prefs.tab_size);
        self.edit(|problem| problem.files.set(name, &Text::from(&*contents)));
        self.open_tab(Tab::File(name.into()));
        self.dialogs.settings = None;
    }
}
