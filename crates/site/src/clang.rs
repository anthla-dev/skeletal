use std::process::Command;

use crate::commands;
use crate::files::{self, Result, WorkFolder};

const RUNNER: &str = "crates/site/src/clang.mjs";

pub(crate) fn run(tool: &str, args: &[&str], given: &[(&str, &[u8])], made: &str) -> Result<Vec<u8>> {
    let folder = WorkFolder::new(made)?;
    for (name, contents) in given {
        files::write(&folder.join(name), contents)?;
    }
    let mut node = Command::new("node");
    node.env("NODE_NO_WARNINGS", "1").arg(RUNNER).arg(folder.as_ref()).args([made, tool]).args(args);
    let ran = commands::run(&mut node)?;
    if ran.status.success() && ran.stderr.is_empty() {
        return files::read(&folder.join(made));
    }
    Err(format!("{tool} {} went wrong:\n{}", args.join(" "), String::from_utf8_lossy(&ran.stderr).trim()).into())
}
