use std::env;
use std::path::Path;
use std::process::Command;

use crate::files::{self, Result};

const TARGET: &str = "wasm32-unknown-unknown";
const USED: &str = "src/engine/engine.wasm";

pub(crate) fn build() -> Result<()> {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let options = ["build", "--quiet", "--release", "--locked", "--package", "engine", "--target", TARGET];
    if !Command::new(cargo).args(options).status()?.success() {
        return Err("the engine did not build".into());
    }
    let engine = files::read(&Path::new("target").join(TARGET).join("release/engine.wasm"))?;
    files::write_if_new(Path::new(USED), &engine)?;
    println!("engine ready in {USED}: {} KB", engine.len().div_ceil(1024));
    Ok(())
}
