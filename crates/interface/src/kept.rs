use std::rc::Rc;

use browser::Text;
use problem::{Problem, keep, take_back};
use serde::{Deserialize, Serialize};

use crate::layout::Panels;
use crate::prefs::Prefs;

#[derive(Debug, Clone)]
pub(crate) struct Kept {
    pub(crate) problem: Rc<Problem>,
    pub(crate) previous: Option<Rc<Problem>>,
    pub(crate) prefs: Prefs,
    pub(crate) panels: Panels,
}

impl PartialEq for Kept {
    fn eq(&self, other: &Self) -> bool {
        let is_same_previous = match (&self.previous, &other.previous) {
            (Some(one), Some(other)) => Rc::ptr_eq(one, other),
            (one, other) => one.is_none() && other.is_none(),
        };
        is_same_previous
            && Rc::ptr_eq(&self.problem, &other.problem)
            && (&self.prefs, &self.panels) == (&other.prefs, &other.panels)
    }
}

#[derive(Serialize, Deserialize)]
struct Head {
    prefs: Prefs,
    panels: Panels,
    texts_of_problem: usize,
}

impl Kept {
    pub(crate) fn keep(&self) {
        let problem = keep(&self.problem);
        let previous = self.previous.as_ref().map_or_default(|previous| keep(previous));
        let head = Head { prefs: self.prefs.clone(), panels: self.panels.clone(), texts_of_problem: problem.len() };
        let head = Text::from(&*serde_json::to_string(&head).unwrap_or_default());
        browser::keep(&[vec![head], problem, previous].concat());
    }

    pub(crate) fn take_back() -> Option<Self> {
        let texts = browser::kept();
        let (head, texts) = texts.split_first()?;
        let head: Head = serde_json::from_str(&head.read()).ok()?;
        let (problem, previous) = texts.split_at_checked(head.texts_of_problem)?;
        Some(Self {
            problem: Rc::new(take_back(problem)?),
            previous: take_back(previous).map(Rc::new),
            prefs: head.prefs,
            panels: head.panels,
        })
    }
}
