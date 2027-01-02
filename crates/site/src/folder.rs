use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::files::{self, Result};
use crate::jobs::Job;
use crate::pack;
use crate::recipe::{Made, Recipe};

pub(crate) struct Folder {
    path: PathBuf,
    wanted: Vec<String>,
}

impl Folder {
    pub(crate) fn new(name: &str, version: &str) -> Self {
        let path = Path::new("public").join(name).join(version);
        Self { path, wanted: Vec::new() }
    }

    pub(crate) fn file(&self, made: &Made) -> PathBuf {
        self.path.join(made.on_the_site())
    }

    pub(crate) fn put(&mut self, name: &str, contents: &[u8]) -> Result<()> {
        self.wanted.push(name.into());
        files::write_if_new(&self.path.join(name), contents)
    }

    pub(crate) fn make<'a>(&mut self, Recipe { makes, make }: Recipe<'a>) -> Option<Job<'a>> {
        let names: Vec<_> = makes.iter().map(Made::on_the_site).collect();
        let targets: Vec<_> = makes.iter().map(|made| (made.is_packed, self.file(made))).collect();
        self.wanted.extend_from_slice(&names);
        if targets.iter().all(|(_, target)| target.exists()) {
            return None;
        }
        Some(Box::new(move || {
            let started = Instant::now();
            let names = names.join(", ");
            let made = make().map_err(|problem| format!("could not make {names}: {problem}"))?;
            for ((is_packed, target), contents) in targets.iter().zip(made) {
                if *is_packed { pack::write(target, &contents) } else { pack::write_unpacked(target, &contents) }?;
            }
            println!("made {names} in {} s", started.elapsed().as_secs());
            Ok(())
        }))
    }

    pub(crate) fn tidy(&self) -> Result<()> {
        keep_only(&self.path, |name| self.wanted.iter().any(|file| file == name))?;
        match (self.path.parent(), self.path.file_name()) {
            (Some(all), Some(version)) => keep_only(all, |name| version == name),
            _ => Ok(()),
        }
    }
}

fn keep_only(folder: &Path, keep: impl Fn(&str) -> bool) -> Result<()> {
    files::names(folder)?.iter().filter(|name| !keep(name)).try_for_each(|name| files::remove(&folder.join(name)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::WorkFolder;

    fn recipe(files: [(&str, bool); 2]) -> Recipe<'static> {
        let makes = files.map(|(file, is_packed)| Made { name: String::new(), file: file.into(), is_packed });
        Recipe::several(makes.into(), || Ok(vec![b"one".into(), b"two".into()]))
    }

    #[test]
    fn a_file_is_made_once_and_kept_until_nothing_wants_it() {
        let work = WorkFolder::new().unwrap();
        let there = |folder: &str| files::names(&work.join(folder)).unwrap();
        let folder = || Folder { path: work.join("2.0"), wanted: Vec::new() };
        files::write(&work.join("1.0/old.bin"), b"").unwrap();
        files::write(&work.join("2.0/a-1.o.bin"), b"").unwrap();

        let mut first = folder();
        first.put("LICENSE.txt", b"MIT").unwrap();
        first.make(recipe([("a-2.wasm", false), ("b-1.o", true)])).unwrap()().unwrap();
        assert_eq!(there("2.0"), ["LICENSE.txt", "a-1.o.bin", "a-2.wasm", "b-1.o.bin"]);
        first.tidy().unwrap();
        assert_eq!(there("2.0"), ["LICENSE.txt", "a-2.wasm", "b-1.o.bin"]);
        assert_eq!(there(""), ["2.0"]);
        assert_eq!(files::read(&work.join("2.0/a-2.wasm")).unwrap(), b"one");
        assert_eq!(pack::read(&work.join("2.0/b-1.o.bin")).unwrap(), b"two");

        assert!(folder().make(recipe([("a-2.wasm", false), ("b-1.o", true)])).is_none());
        files::remove(&work.join("2.0/b-1.o.bin")).unwrap();
        assert!(folder().make(recipe([("a-2.wasm", false), ("b-1.o", true)])).is_some());
    }
}
