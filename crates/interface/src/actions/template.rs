use browser::Text;

use crate::App;
use crate::dialogs::TemplateForm;
use crate::prefs::default_template;

impl App {
    fn default_template(&self) -> Text {
        Text::from(&*default_template(self.prefs.tab_size))
    }

    pub(crate) fn edit_template(&mut self) {
        self.dialogs.template = Some(TemplateForm { draft: Text::from(&*self.prefs.starting_code()) });
    }

    pub(crate) fn restore_template(&mut self) {
        let draft = self.default_template();
        if let Some(form) = &mut self.dialogs.template {
            form.draft = draft;
        }
    }

    pub(crate) fn use_template(&mut self) {
        let Some(TemplateForm { draft }) = self.dialogs.template.take() else { return };
        let template = (draft != self.default_template()).then(|| draft.read());
        self.set_prefs(|prefs| prefs.template = template);
    }
}
