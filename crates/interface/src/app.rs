use std::rc::Rc;

use browser::{Text, window_size};
use problem::{CaseId, Problem, Side, Tab};
use services::{CodeHelp, HelpEvent, Intelligence, Services, Wishes};
use view::{App as Drawn, Element, Focus, Link};

use crate::dialogs::Dialogs;
use crate::dock::Dock;
use crate::editing::Editing;
use crate::judging::Judging;
use crate::kept::Kept;
use crate::layout::{Panel, first_panels};
use crate::platform::Platform;
use crate::prefs::Prefs;
use crate::run::Run;
use crate::tabs::Tabs;
use crate::terminal::Terminal;
use crate::typing::Edits;
use crate::views;
use crate::work::Work;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Wanted {
    Case(CaseId),
    CaseText(CaseId, Side),
    Menu,
    NewName,
    OpenTab,
    Rescue,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Renaming {
    pub(crate) name: String,
    pub(crate) typed: String,
    pub(crate) is_in_a_tab: bool,
}

#[derive(Debug)]
struct Told {
    problem: Rc<Problem>,
    kept: Option<Kept>,
    wishes: Wishes,
}

pub struct App {
    pub(crate) link: Link<Self>,
    pub(crate) services: Services,
    pub(crate) help: CodeHelp,
    pub(crate) platform: Platform,
    pub(crate) compiler: String,
    pub(crate) broken: Option<String>,
    pub(crate) work: Work,
    pub(crate) prefs: Prefs,
    pub(crate) dock: Dock,
    pub(crate) tabs: Tabs,
    pub(crate) judging: Judging,
    pub(crate) editing: Editing,
    pub(crate) terminal: Terminal,
    pub(crate) intelligence: Intelligence,
    pub(crate) dialogs: Dialogs,
    pub(crate) edits: Edits,
    pub(crate) renaming: Option<Renaming>,
    pub(crate) wanted: Option<Wanted>,
    told: Told,
}

impl App {
    pub(crate) fn new(link: Link<Self>, clang_version: &str) -> Self {
        let mut app = Self::of(link, clang_version, window_size(), None);
        app.start_where_the_code_goes();
        app.import_from_address();
        app
    }

    pub(crate) fn broken(link: Link<Self>, clang_version: &str, message: String) -> Self {
        let mut app = Self::of(link, clang_version, (0.0, 0.0), Kept::take_back());
        app.break_down(message);
        app
    }

    pub(crate) fn break_down(&mut self, message: String) {
        self.judging.stop();
        self.broken = Some(message);
        self.wanted = Some(Wanted::Rescue);
    }

    pub(crate) fn try_again(&mut self) {
        self.broken = None;
        self.judging.start_over(Run::default());
        self.dock = Dock::new(window_size(), self.dock.panels.clone());
        self.tabs = Tabs::default();
        self.dialogs = Dialogs::default();
        self.renaming = None;
        self.edits.clear();
        self.editing.loading = None;
    }

    fn of(link: Link<Self>, clang_version: &str, window: (f64, f64), kept: Option<Kept>) -> Self {
        let platform = Platform::here();
        let Kept { problem, previous, prefs, panels } = kept.unwrap_or_else(|| {
            let prefs = Prefs::new(platform.font_size());
            let problem = Rc::new(Problem::new(Text::from(&*prefs.starting_code())));
            Kept { problem, previous: None, prefs, panels: first_panels() }
        });
        let services = Services::default();
        let hears = link.clone();
        let help = services.help(Rc::clone(&problem), move |event| hears.update(|app| app.hear_help(event)));
        let version = clang_version.split('.').next().unwrap_or_default();
        Self {
            link,
            services,
            help,
            platform,
            compiler: format!("Clang {version}"),
            broken: None,
            told: Told { problem: Rc::clone(&problem), kept: None, wishes: Wishes::default() },
            work: Work::new(problem, previous),
            prefs,
            dock: Dock::new(window, panels),
            tabs: Tabs::default(),
            judging: Judging::default(),
            editing: Editing::default(),
            terminal: Terminal::default(),
            intelligence: Intelligence::default(),
            dialogs: Dialogs::default(),
            edits: Edits::new(),
            renaming: None,
            wanted: None,
        }
    }

    pub(crate) fn problem(&self) -> &Rc<Problem> {
        &self.work.problem
    }

    pub(crate) fn shown_tabs(&self) -> Tabs {
        self.tabs.visible(self.problem(), !self.dock.has(Panel::Files))
    }

    pub(crate) fn wants(&self, wanted: &Wanted) -> Option<Focus> {
        (self.wanted.as_ref() == Some(wanted)).then_some(Focus::Whole)
    }

    pub(crate) fn show_tab(&mut self, tab: Tab) {
        self.tabs = self.shown_tabs();
        self.tabs.show(tab);
    }

    fn hear_help(&mut self, event: HelpEvent) {
        match event {
            HelpEvent::Diagnostics(found) => self.editing.diagnostics = found,
            HelpEvent::Intelligence(now) => self.intelligence = now,
        }
    }

    fn tell_help(&mut self) {
        let now = Rc::clone(self.problem());
        let before = std::mem::replace(&mut self.told.problem, Rc::clone(&now));
        if !Rc::ptr_eq(&before, &now) {
            if (now.std, &now.source, &now.files) != (before.std, &before.source, &before.files) {
                self.help.edited(now);
            }
            self.judging.forget_old_opinions(&self.work.problem);
        }
        self.help.hold(self.judging.run.is_busy());
        let wishes = Wishes { clangd: self.prefs.clangd, squiggles: self.prefs.squiggles };
        if self.told.wishes != wishes {
            self.told.wishes = wishes;
            self.help.follow(wishes);
        }
    }

    fn keep(&mut self) {
        let kept = Kept {
            problem: Rc::clone(self.problem()),
            previous: self.work.previous.as_ref().map(|previous| Rc::clone(&previous.problem)),
            prefs: self.prefs.clone(),
            panels: self.dock.panels.clone(),
        };
        if self.told.kept.as_ref() != Some(&kept) {
            kept.keep();
            self.told.kept = Some(kept);
        }
    }
}

impl Drawn for App {
    fn view(&self) -> Element<Self> {
        self.broken.as_ref().map_or_else(|| views::app(self), |message| views::recovery(self, message))
    }

    fn changed(&mut self) {
        self.keep();
        if self.broken.is_none() {
            self.tell_help();
        }
    }

    fn drawn(&mut self) {
        self.wanted = None;
        if self.broken.is_none() {
            self.tell_editor();
            self.tell_template_editor();
            self.tell_terminal();
        }
    }
}
