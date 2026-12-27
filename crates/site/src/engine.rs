use std::env;
use std::path::Path;
use std::process::Command;

use crate::files::{self, Result};

const TARGET: &str = "wasm32-unknown-unknown";
const MODULES: [&str; 2] = ["engine", "runner"];
const USED_FROM: &str = "src/engine";

pub(crate) fn build() -> Result<()> {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let packages = MODULES.iter().flat_map(|module| ["--package", module]);
    let status = Command::new(cargo)
        .args(["build", "--quiet", "--release", "--locked", "--target", TARGET])
        .args(packages)
        .status()?;
    if !status.success() {
        return Err("the engine did not build".into());
    }
    let built = Path::new("target").join(TARGET).join("release");
    for module in MODULES {
        let name = format!("{module}.wasm");
        let code = files::read(&built.join(&name))?;
        files::write_if_new(&Path::new(USED_FROM).join(&name), &code)?;
        println!("{USED_FROM}/{name} is ready: {} KB", code.len().div_ceil(1024));
    }
    Ok(())
}
