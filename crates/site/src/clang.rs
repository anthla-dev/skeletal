use std::path::PathBuf;
use std::process::Command;

use serde_json::json;
use toolchain::{CLANG, Order};

use crate::files::{self, Result, WorkFolder};
use crate::jobs::Once;
use crate::packages::Package;
use crate::{commands, engine, system_files};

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
        self.package.file("gen").join(CLANG)
    }

    pub(crate) fn system(&self) -> Result<&[u8]> {
        self.system.get(|| system_files::collect(&self.package)).map(Vec::as_slice)
    }

    pub(crate) fn run(&self, orders: &[Order], given: &[(&str, &[u8])]) -> Result<Vec<Vec<u8>>> {
        engine::build()?;
        let folder = WorkFolder::new()?;
        let names: Vec<_> = given.iter().map(|(name, _)| name).collect();
        let task = json!({ "orders": orders, "given": names });
        files::write(&folder.join("task.json"), task.to_string().as_bytes())?;
        for (number, (_, contents)) in given.iter().enumerate() {
            files::write(&folder.join(&format!("given-{number}")), contents)?;
        }
        let ran = commands::run(Command::new("node").arg(RUNNER).arg(folder.as_ref()).arg(self.file()))?;
        if !ran.status.success() || !ran.stderr.is_empty() {
            return Err(format!("Clang says:\n{}", String::from_utf8_lossy(&ran.stderr).trim()).into());
        }
        (0..orders.len()).map(|number| files::read(&folder.join(&format!("made-{number}")))).collect()
    }
}
