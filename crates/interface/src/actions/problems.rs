use std::rc::Rc;

use browser::{Download, File, Task, Text, address_hash, ask, forget_address_hash, pick_file, say, sleep};
use common::limits::LIMITS;
use common::text::bytes;
use problem::{Imported, Opened, Problem, download_name, import, open, save, saved_name, too_big_to_save};
use statement::{LINK_START, Statement, read_link};

use crate::App;
use crate::dialogs::ImportForm;
use crate::layout::Panel;
use crate::prefs::start_position;
use crate::run::Run;
use crate::tabs::Tabs;
use crate::work::Previous;

const DRAWN_MS: f64 = 200.0;
const PROBLEM_FILES: &str = ".skeletal.json,.json,application/json";
const UNREADABLE_LINK: &str = "This link should bring a problem from Codeforces, but Skeletal can’t read it. \
                               Open Import and paste the text of the problem’s page instead.";

fn say_any(message: Option<String>) {
    if let Some(message) = message {
        say(&message);
    }
}

impl App {
    fn starting_code(&self) -> Text {
        Text::from(&*self.prefs.starting_code())
    }

    pub(crate) fn has_code(&self) -> bool {
        self.problem().has_code(&self.starting_code())
    }

    pub(crate) fn has_work(&self) -> bool {
        !self.work.is_new(&self.prefs.starting_code())
    }

    pub(crate) fn would_lose_work(&self) -> bool {
        self.work.previous.is_some() || self.has_work()
    }

    pub(crate) fn edit(&mut self, change: impl FnOnce(&mut Problem)) {
        self.work.edit(change);
    }

    pub(crate) fn start_where_the_code_goes(&mut self) {
        self.editing.reveal = start_position(&self.problem().source.read());
    }

    fn show_problem(&mut self, next: Previous) {
        self.judging.start_over(next.run);
        self.editing.diagnostics.clear();
        self.edits.clear();
        self.renaming = None;
        self.tabs = next.tabs;
        self.work.problem = next.problem;
        self.work.generation += 1;
        self.terminal.start_new_problem();
    }

    fn replace_problem(&mut self, next: Problem) {
        let can_be_opened_again = self.work.is_as_on_disk() && self.work.previous.is_some();
        if self.has_work() && !can_be_opened_again {
            let run = if self.judging.run.is_busy() { Run::default() } else { self.judging.run.clone() };
            self.work.previous = Some(Previous { problem: Rc::clone(self.problem()), tabs: self.tabs.clone(), run });
        }
        self.show_problem(Previous { problem: Rc::new(next), tabs: Tabs::default(), run: Run::default() });
        self.start_where_the_code_goes();
    }

    pub(crate) fn new_problem(&mut self) {
        self.replace_problem(Problem::new(self.starting_code()));
    }

    pub(crate) fn bring_back_previous(&mut self) {
        let question = || {
            let name = self.work.previous_name();
            format!("Bring back {name}? This clears the problem you have open now.")
        };
        if self.work.previous.is_none() || self.has_work() && !ask(&question()) {
            return;
        }
        if let Some(previous) = self.work.previous.take() {
            self.show_problem(previous);
        }
    }

    pub(crate) fn open_import(&mut self) {
        self.dialogs.import = Some(ImportForm::new(!self.problem().has_details()));
    }

    fn import_statement(&mut self, statement: &Statement, keeps_code: bool) -> Option<String> {
        let mut base = Problem::new(self.starting_code());
        if keeps_code {
            let Problem { source, files, std, .. } = &**self.problem();
            (base.source, base.files, base.std) = (source.clone(), files.clone(), *std);
        }
        let Imported { problem, notes } = import(statement, base);
        self.replace_problem(problem);
        if !self.dock.has(Panel::Cases) {
            self.dock.turn(Panel::Cases, true);
        }
        let name = if statement.name.is_empty() { "the samples" } else { &statement.name };
        (!notes.is_empty()).then(|| format!("Imported {name}.\n\n{}", notes.join("\n")))
    }

    pub(crate) fn import_copied(&mut self, copied: &Text) -> bool {
        let Some(statement) = statement::read(&copied.read()) else {
            if let Some(form) = &mut self.dialogs.import {
                let message =
                    "Skeletal finds no problem in this text. Copy the whole page of one problem on Codeforces.";
                form.message = Some(message.into());
            }
            return false;
        };
        let keeps_code = self.dialogs.import.take().is_some_and(|form| form.keeps_code) && self.has_code();
        say_any(self.import_statement(&statement, keeps_code));
        true
    }

    pub(crate) fn import_from_address(&mut self) {
        let address = address_hash();
        if !address.starts_with(LINK_START) {
            return;
        }
        forget_address_hash();
        let message = match read_link(&address) {
            Some(statement) => self.import_statement(&statement, false),
            None => Some(UNREADABLE_LINK.into()),
        };
        self.work.says_later = message.map(|message| {
            Task::start(async move {
                sleep(DRAWN_MS).await;
                say(&message);
            })
        });
    }

    pub(crate) fn pick_problem(&mut self) {
        let link = self.link.clone();
        self.work.picking = Some(Task::start(async move {
            let Some(file) = pick_file(PROBLEM_FILES).await else { return };
            let is_too_big = file.bytes() > LIMITS.problem_file_bytes.into();
            let contents = if is_too_big { None } else { file.read().await };
            link.update(move |app| say_any(app.open_file(&file, contents.as_ref())));
        }));
    }

    fn open_file(&mut self, file: &File, contents: Option<&Text>) -> Option<String> {
        let (name, size, most) = (file.name(), file.bytes(), LIMITS.problem_file_bytes.into());
        if size > most {
            let (size, most) = (bytes(size), bytes(most));
            return Some(format!("Skeletal can’t open {name}. It has {size}, and a problem file can hold {most}."));
        }
        let Some(contents) = contents else {
            return Some(format!(
                "Your browser couldn’t read {name}. It may have been moved or changed since you picked it."
            ));
        };
        let Opened { problem, left_out } = match open(contents, Problem::new(self.starting_code())) {
            Ok(opened) => opened,
            Err(why) => return Some(format!("Skeletal can’t open {name}. {why}")),
        };
        self.replace_problem(problem);
        self.work.on_disk = left_out.is_none().then(|| Rc::clone(self.problem()));
        left_out.map(|left_out| format!("Opened {name}, but some of it was left out: {left_out}."))
    }

    pub(crate) fn download_code(&self) {
        let problem = self.problem();
        Download::new(std::slice::from_ref(&problem.source), "text/x-c++src").save_as(&download_name(&problem.name));
    }

    pub(crate) fn download_problem(&self) {
        let problem = self.problem();
        let contents = Download::new(&save(problem), "application/json");
        match too_big_to_save(contents.bytes()) {
            Some(why) => say(&why),
            None => contents.save_as(&saved_name(&problem.name)),
        }
    }
}
