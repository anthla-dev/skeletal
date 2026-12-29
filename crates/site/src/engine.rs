use std::env;
use std::path::Path;
use std::process::Command;

use crate::files::{self, Result};
use crate::jobs::Once;
use crate::packages;

const TARGET: &str = "wasm32-unknown-unknown";
const MODULES: [&str; 3] = ["engine", "runner", "builder"];
const USED_FROM: &str = "src/engine";

static BUILT: Once<()> = Once::new();

pub(crate) fn build() -> Result<()> {
    BUILT.get(build_now).copied()
}

fn build_now() -> Result<()> {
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
        keep(module, &files::read(&built.join(module).with_extension("wasm"))?)?;
    }
    keep("zstd", &packages::zstd_decoder()?)
}

fn keep(module: &str, code: &[u8]) -> Result<()> {
    let file = Path::new(USED_FROM).join(module).with_extension("wasm");
    println!("{} is ready: {} KB", file.display(), code.len().div_ceil(1024));
    files::write_if_new(&file, code)
}
