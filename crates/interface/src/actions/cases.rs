use std::rc::Rc;

use browser::{Task, Text};
use problem::{CaseId, Problem, Side, Tab};
use services::RunEvent;

use crate::App;
use crate::app::Wanted;
use crate::layout::Panel;
use crate::run::Scope;
use crate::typing::LastEdit;

impl App {
    pub(crate) fn add_case(&mut self) {
        let mut added = None;
        self.edit(|problem| added = problem.add_case());
        self.wanted = added.map(Wanted::Case);
    }

    pub(crate) fn remove_case(&mut self, id: CaseId) {
        self.edit(|problem| problem.remove_case(id));
        self.judging.run.cases.remove(&id);
    }

    pub(crate) fn type_in_case(&mut self, id: CaseId, side: Side, text: &Text) {
        let before = self.problem().text(&Tab::Case(id, side)).unwrap_or_default();
        let last = LastEdit::of(&before, text);
        if matches!(last, LastEdit::Paste { .. }) {
            self.wanted = Some(Wanted::CaseText(id, side));
        }
        self.edits.insert((id, side), last);
        self.edit(|problem| problem.set_case_text(id, side, text));
    }

    pub(crate) fn reset_case(&mut self, id: CaseId, side: Side, text: &Text) {
        self.edits.insert((id, side), LastEdit::Reset);
        self.wanted = Some(Wanted::CaseText(id, side));
        self.edit(|problem| problem.set_case_text(id, side, text));
    }

    pub(crate) fn undo_paste(&mut self, id: CaseId, side: Side) {
        let now = self.problem().text(&Tab::Case(id, side));
        if let Some(LastEdit::Paste { before, after }) = self.edits.get(&(id, side))
            && now.as_ref() == Some(after)
        {
            let before = before.clone();
            self.reset_case(id, side, &before);
        }
    }

    pub(crate) fn run_cases(&mut self, scope: Scope) {
        let problem = Rc::clone(self.problem());
        let tests = self.judging.run.chosen(&problem.tests, scope);
        if tests.is_empty() || !self.dock.show(Panel::Cases) {
            return;
        }
        self.judging.stop();
        self.judging.run.begin(tests.iter().map(|test| test.id).collect());
        self.judging.runs += 1;
        let (run, link) = (self.judging.runs, self.link.clone());
        let ran = Rc::clone(&problem);
        let tell = move |event| {
            let ran = Rc::clone(&ran);
            link.update(move |app| app.hear_run(run, &ran, event));
        };
        self.judging.running = Some((run, self.services.start_run(problem, tests, tell)));
    }

    fn hear_run(&mut self, run: u32, problem: &Problem, event: RunEvent) {
        if self.judging.running.as_ref().is_none_or(|(current, _)| *current != run) {
            return;
        }
        match &event {
            RunEvent::Finished { .. } | RunEvent::Failed { .. } => self.judging.running = None,
            RunEvent::Compiled { result } => {
                if !result.ok {
                    self.dock.show(Panel::Output);
                }
                if result.reason.is_none() {
                    self.help.built(problem, result.diagnostics.clone());
                }
            }
            _ => {}
        }
        self.judging.run.hear(event);
    }

    pub(crate) fn use_output(&mut self, id: CaseId) {
        let output = self.judging.run.result(id).and_then(|result| result.outcome.stdout.as_deref()).map(Text::from);
        if let Some(output) = output {
            self.edit(|problem| problem.set_case_text(id, Side::Expected, &output));
        }
    }

    pub(crate) fn ask_gcc(&mut self, id: CaseId) {
        let problem = Rc::clone(self.problem());
        let Some(test) = problem.case(id).cloned() else { return };
        let (services, link) = (self.services.clone(), self.link.clone());
        let (asked, about) = (Rc::clone(&problem), test.clone());
        let question = Task::start(async move {
            let result = services.ask_gcc(&asked, &about).await;
            link.update(move |app| app.judging.hear_opinion(id, result));
        });
        self.judging.ask(problem, test, question);
    }
}
