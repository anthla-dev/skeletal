use std::error::Error;
use std::path::{Path, PathBuf};
use std::{fs, io, process};

pub(crate) type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

pub(crate) const WORK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/site");

fn said<T>(what: &str, path: &Path, done: io::Result<T>) -> Result<T> {
    done.map_err(|err| format!("could not {what} {}: {err}", path.display()).into())
}

pub(crate) fn read(path: &Path) -> Result<Vec<u8>> {
    said("read", path, fs::read(path))
}

pub(crate) fn read_text(path: &Path) -> Result<String> {
    said("read", path, fs::read_to_string(path))
}

pub(crate) fn write(path: &Path, contents: &[u8]) -> Result<()> {
    if let Some(folder) = path.parent() {
        said("make", folder, fs::create_dir_all(folder))?;
    }
    let unfinished = path.with_added_extension("tmp");
    said("write", &unfinished, fs::write(&unfinished, contents))?;
    said("write", path, fs::rename(&unfinished, path))
}

pub(crate) fn write_if_new(path: &Path, contents: &[u8]) -> Result<()> {
    if fs::read(path).is_ok_and(|there| there == contents) { Ok(()) } else { write(path, contents) }
}

pub(crate) fn names(folder: &Path) -> Result<Vec<String>> {
    let entries = said("read", folder, fs::read_dir(folder).and_then(Iterator::collect::<io::Result<Vec<_>>>))?;
    let mut names: Vec<_> = entries.iter().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    Ok(names)
}

pub(crate) fn remove(path: &Path) -> Result<()> {
    said("remove", path, if path.is_dir() { fs::remove_dir_all(path) } else { fs::remove_file(path) })
}

pub(crate) struct WorkFolder(PathBuf);

impl WorkFolder {
    pub(crate) fn new(name: &str) -> Result<Self> {
        let folder = Path::new(WORK).join(format!("{}-{name}", process::id()));
        said("make", &folder, fs::create_dir_all(&folder))?;
        Ok(Self(folder))
    }

    pub(crate) fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl AsRef<Path> for WorkFolder {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for WorkFolder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap_or_default();
    }
}
