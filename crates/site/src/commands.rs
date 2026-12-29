use std::process::{Command, Output};

use crate::files::Result;

pub(crate) fn run(command: &mut Command) -> Result<Output> {
    let name = command.get_program().to_string_lossy().into_owned();
    command.output().map_err(|err| format!("could not start {name}: {err}").into())
}

pub(crate) fn output(command: &mut Command) -> Result<Vec<u8>> {
    let ran = run(command)?;
    if ran.status.success() {
        return Ok(ran.stdout);
    }
    let name = command.get_program().to_string_lossy();
    Err(format!("{name} failed: {}", String::from_utf8_lossy(&ran.stderr).trim()).into())
}
