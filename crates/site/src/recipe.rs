use std::collections::BTreeMap;

use crate::files::Result;
use crate::hash::named;

type Contents = Vec<Vec<u8>>;

pub(crate) struct Recipe<'a> {
    pub(crate) makes: Vec<Made>,
    pub(crate) make: Box<dyn FnOnce() -> Result<Contents> + Send + 'a>,
}

pub(crate) struct Made {
    pub(crate) name: String,
    pub(crate) file: String,
    pub(crate) is_packed: bool,
}

impl Made {
    pub(crate) fn from(name: &str, recipe: &[&str]) -> Self {
        let file = name.rsplit_once('/').map_or(name, |(_, file)| file);
        Self { name: name.into(), file: named(file, recipe), is_packed: true }
    }

    pub(crate) fn folder(name: &str, recipe: &[&str]) -> Self {
        Self { name: name.into(), ..Self::from(&format!("{name}.bundle"), recipe) }
    }

    pub(crate) fn unpacked(self) -> Self {
        Self { is_packed: false, ..self }
    }

    pub(crate) fn on_the_site(&self) -> String {
        if self.is_packed { format!("{}.bin", self.file) } else { self.file.clone() }
    }
}

impl<'a> Recipe<'a> {
    pub(crate) fn new(makes: Made, make: impl FnOnce() -> Result<Vec<u8>> + Send + 'a) -> Self {
        Self::several(vec![makes], || Ok(vec![make()?]))
    }

    pub(crate) fn several(makes: Vec<Made>, make: impl FnOnce() -> Result<Contents> + Send + 'a) -> Self {
        Self { makes, make: Box::new(make) }
    }
}

pub(crate) fn files_by_name<'r, 'a: 'r>(
    recipes: impl IntoIterator<Item = &'r Recipe<'a>>,
) -> BTreeMap<&'r str, &'r str> {
    recipes.into_iter().flat_map(|recipe| &recipe.makes).map(|made| (&*made.name, &*made.file)).collect()
}
