use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;
use serde_json::json;
use toolchain::{Built, Order};

use crate::files::{self, Result, WorkFolder};
use crate::jobs::Once;
use crate::packages::Package;
use crate::{commands, engine, system_files};

const MODULE: &str = "gen/llvm.core.wasm";
const RUNNER: &str = "crates/site/src/clang.mjs";

pub(crate) struct Clang {
    package: Package,
    system: Once<Vec<u8>>,
}

impl Clang {
    pub(crate) fn find() -> Result<Self> {
        Ok(Self { package: Package::new("@yowasp/clang")?, system: Once::default() })
    }

    #[cfg(test)]
    pub(crate) fn of_version(version: &str) -> Self {
        Self { package: Package { folder: PathBuf::new(), version: version.into() }, system: Once::default() }
    }

    pub(crate) fn version(&self) -> &str {
        &self.package.version
    }

    pub(crate) fn file(&self) -> PathBuf {
        self.package.file(MODULE)
    }

    pub(crate) fn system(&self) -> Result<&[u8]> {
        self.system.get(|| system_files::collect(&self.package)).map(Vec::as_slice)
    }

    pub(crate) fn run(&self, orders: &[Order], given: &[(&str, &[u8])]) -> Result<Vec<Vec<u8>>> {
        let folder = WorkFolder::new()?;
        let Done { built, .. } = obey(&folder, &self.file(), orders, &give(&folder, given)?)?;
        if let Some(Built { log, reason, .. }) = built.iter().find(|built| !built.log.is_empty() || !built.ok) {
            return Err(format!("Clang says:\n{log}{}", reason.as_deref().unwrap_or_default()).into());
        }
        (0..orders.len()).map(|number| files::read(&folder.join(&format!("made-{number}")))).collect()
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct Done {
    pub(crate) built: Vec<Built>,
    pub(crate) marks: Vec<i32>,
}

pub(crate) fn give<'n>(folder: &WorkFolder, given: &[(&'n str, impl AsRef<[u8]>)]) -> Result<Vec<(&'n str, PathBuf)>> {
    let give = |(number, (name, contents)): (usize, &(&'n str, _))| {
        let path = folder.join(&format!("given-{number}"));
        files::write(&path, AsRef::as_ref(contents)).map(|()| (*name, path))
    };
    given.iter().enumerate().map(give).collect()
}

pub(crate) fn obey(folder: &WorkFolder, clang: &Path, orders: &[Order], given: &[(&str, PathBuf)]) -> Result<Done> {
    engine::build()?;
    let task = json!({ "orders": orders, "given": given });
    files::write(&folder.join("task.json"), task.to_string().as_bytes())?;
    commands::output(Command::new("node").arg(RUNNER).arg(folder.as_ref()).arg(clang))?;
    Ok(serde_json::from_slice(&files::read(&folder.join("done.json"))?)?)
}
