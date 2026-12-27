use std::collections::BTreeSet;

use browser::{Answers, Asked, Edited, Editor, Editors, Node, Task, Text, has_focus};
use common::files::SOURCE;
use problem::{Tab, has_undrawn_text, is_cpp};
use serde_json::json;
use services::Question;
use source::{Diagnostic, Scope, Severity, enclosing};

use crate::App;
use crate::language::for_monaco;
use crate::run;

const CPP: &str = "skeletal-cpp";
const PLAIN: &str = "plaintext";
const TEMPLATE: &str = "template:main.cpp";

#[derive(Debug, Default)]
struct Shown {
    tab: Option<Tab>,
    text: Text,
    generation: u32,
    wraps: bool,
    options: String,
    markers: String,
    known: BTreeSet<Tab>,
}

#[derive(Debug)]
struct TemplateEditor {
    editor: Editor,
    text: Text,
}

#[derive(Debug)]
pub(crate) struct Editing {
    pub(crate) host: Node,
    pub(crate) template_host: Node,
    pub(crate) loading: Option<Task>,
    editors: Option<(Editors, Answers)>,
    editor: Option<(Editor, Shown)>,
    template: Option<TemplateEditor>,
    pub(crate) diagnostics: Vec<Diagnostic>,
    pub(crate) scopes: Vec<Scope>,
    pub(crate) reveal: Option<(u32, u32)>,
    pub(crate) wants_focus: bool,
}

impl Default for Editing {
    fn default() -> Self {
        let host = || {
            let host = Node::element("div");
            host.set("class", "editor-host");
            host
        };
        Self {
            host: host(),
            template_host: host(),
            loading: None,
            editors: None,
            editor: None,
            template: None,
            diagnostics: Vec::new(),
            scopes: Vec::new(),
            reveal: None,
            wants_focus: false,
        }
    }
}

fn is_code(tab: &Tab) -> bool {
    matches!(tab, Tab::Source) || matches!(tab, Tab::File(name) if is_cpp(name))
}

fn markers_of(found: &[Diagnostic], tab: &Tab) -> String {
    let is_here = |found: &&Diagnostic| {
        let file = found.file.as_deref().unwrap_or(SOURCE);
        *tab == Tab::named(file)
    };
    let marker = |found: &Diagnostic| {
        json!({
            "line": found.line,
            "column": found.column,
            "endLine": found.end_line.unwrap_or(found.line),
            "endColumn": found.end_column,
            "message": found.message,
            "isWarning": found.severity == Severity::Warning,
        })
    };
    json!(found.iter().filter(is_here).map(marker).collect::<Vec<_>>()).to_string()
}

impl App {
    fn editor_options(&self, wraps: bool) -> String {
        let prefs = &self.prefs;
        let options = json!({
            "autocomplete": prefs.autocomplete,
            "closesBrackets": prefs.closes_brackets,
            "font": self.platform.mono_font(),
            "fontSize": prefs.font_size,
            "lineHeight": self.platform.line_height(prefs.font_size),
            "minimap": prefs.minimap,
            "tabSize": prefs.tab_size,
            "wraps": wraps,
        });
        options.to_string()
    }

    fn load_editors(&mut self) {
        let link = self.link.clone();
        self.editing.loading.get_or_insert_with(|| {
            Task::start(async move {
                let loaded = Editors::load().await;
                link.update(|app| match loaded {
                    Ok(editors) => app.take_editors(editors),
                    Err(message) => app.break_down(message),
                });
            })
        });
    }

    fn take_editors(&mut self, editors: Editors) {
        let link = self.link.clone();
        let answers = editors.answer_with(move |asked| {
            let answer = link.read(|app| app.answer(asked)).flatten();
            async move { answer?.await }
        });
        self.editing.editors = Some((editors, answers));
        let (services, link) = (self.services.clone(), self.link.clone());
        browser::spawn(async move {
            let Some(problem) = link.read(|app| app.problem().clone()) else { return };
            services.start_early(move || link.read(|app| app.problem().clone()).unwrap_or(problem.clone())).await;
        });
    }

    fn answer(&self, asked: Asked) -> Option<impl Future<Output = Option<String>> + use<>> {
        let Asked { about, trigger, line, column } = asked;
        let question = Question::about(&about, trigger)?;
        let answer = self.help.ask(question.clone(), line, column);
        Some(async move { for_monaco(&question, answer.await?.get()) })
    }

    fn open_editor(&self) -> Option<(Editor, Shown)> {
        let (editors, _) = self.editing.editors.as_ref()?;
        let link = self.link.clone();
        let hear = move |edited| link.update(move |app| app.hear_editor(edited));
        Some((Editor::open(editors, &self.editing.host, true, hear), Shown::default()))
    }

    pub(crate) fn tell_editor(&mut self) {
        let wants_focus = std::mem::take(&mut self.editing.wants_focus) && self.renaming.is_none();
        let known = self.editing.editor.take();
        let is_first = known.is_none();
        let Some((editor, shown)) = known.or_else(|| self.open_editor()) else { return self.load_editors() };
        let tabs = self.shown_tabs();
        let (tab, generation) = (tabs.active.clone(), self.work.generation);
        let text = self.problem().text(&tab).unwrap_or_default();
        let is_same_tab = shown.tab.as_ref() == Some(&tab);
        let is_same_text = shown.text == text;
        let is_same_problem = shown.generation == generation;
        let wraps = if is_same_text { shown.wraps } else { has_undrawn_text(&text) };
        let options = self.editor_options(wraps);
        if shown.options != options {
            editor.configure(&options);
        }
        if !is_same_tab {
            editor.show(&tab.to_string(), if is_code(&tab) { CPP } else { PLAIN }, &text);
        } else if !is_same_text && is_same_problem {
            editor.write(&text);
        }
        let mut known = shown.known;
        let is_gone = |known: &Tab| *known != tab && !(is_same_problem && self.can_come_back(known, &tabs.open));
        for gone in known.extract_if(.., is_gone) {
            editor.forget(&gone.to_string());
        }
        known.insert(tab.clone());
        if !is_same_problem {
            editor.reset(&text);
        }
        let markers = markers_of(&self.editing.diagnostics, &tab);
        if !is_same_tab || shown.markers != markers {
            editor.mark(&markers);
        }
        match self.editing.reveal.take() {
            Some((line, column)) => editor.reveal(line, column, is_first),
            None if wants_focus || is_first && !has_focus() => editor.focus(),
            None => {}
        }
        self.editing.editor =
            Some((editor, Shown { tab: Some(tab), text, generation, wraps, options, markers, known }));
    }

    fn can_come_back(&self, tab: &Tab, open: &[Tab]) -> bool {
        match tab {
            Tab::Source | Tab::File(_) => self.problem().has(tab),
            Tab::Case(..) => open.contains(tab),
        }
    }

    fn hear_editor(&mut self, edited: Edited) {
        match edited {
            Edited::Text(text) => self.hear_typing(&text),
            Edited::Cursor(units) => {
                let shown = self.editing.editor.as_ref().filter(|(_, shown)| shown.tab.as_ref().is_some_and(is_code));
                self.editing.scopes =
                    shown.map_or_default(|(_, shown)| enclosing(&shown.text.first_units(units).read()));
            }
            Edited::Command(name) => match &*name {
                "run" => self.run_cases(run::Scope::All),
                "rerun" => self.run_cases(run::Scope::Failing),
                "save" => self.download_code(),
                _ => {}
            },
        }
    }

    fn hear_typing(&mut self, text: &Text) {
        let Some(tab) = self.editing.editor.as_ref().and_then(|(_, shown)| shown.tab.clone()) else { return };
        self.edit(|problem| problem.set_text(&tab, text));
        let kept = self.problem().text(&tab).unwrap_or_default();
        if let Some((editor, shown)) = &mut self.editing.editor {
            if kept.units() < text.units() {
                editor.cut(kept.units());
            }
            shown.wraps = has_undrawn_text(&kept);
            shown.text = kept;
        }
    }

    pub(crate) fn tell_template_editor(&mut self) {
        let (Some((editors, _)), Some(form)) = (&self.editing.editors, &self.dialogs.template) else {
            self.editing.template = None;
            return;
        };
        match &mut self.editing.template {
            Some(known) if known.text != form.draft => {
                known.editor.write(&form.draft);
                known.text = form.draft.clone();
            }
            Some(_) => {}
            None => {
                let link = self.link.clone();
                let editor = Editor::open(editors, &self.editing.template_host, false, move |edited| {
                    link.update(move |app| app.hear_template(edited));
                });
                editor.configure(&self.editor_options(false));
                editor.show(TEMPLATE, CPP, &form.draft);
                editor.focus();
                self.editing.template = Some(TemplateEditor { editor, text: form.draft.clone() });
            }
        }
    }

    fn hear_template(&mut self, edited: Edited) {
        if let (Edited::Text(text), Some(known), Some(form)) =
            (edited, &mut self.editing.template, &mut self.dialogs.template)
        {
            known.text = text.clone();
            form.draft = text;
        }
    }
}
