use std::env;
use std::path::Path;
use std::process::Command;

use wasm_bindgen_cli_support::Bindgen;

use crate::files::{self, Result};
use crate::jobs::Once;
use crate::packages;

const TARGET: &str = "wasm32-unknown-unknown";
const PAGE: &str = "page";
const OF_THE_WORKERS: [&str; 2] = ["runner", "builder"];
const USED_FROM: &str = "src/engine";

static BUILT: Once<()> = Once::new();

pub(crate) fn build() -> Result<()> {
    BUILT.get(build_now).copied()
}

fn build_now() -> Result<()> {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let packages = [PAGE].into_iter().chain(OF_THE_WORKERS).flat_map(|module| ["--package", module]);
    let status = Command::new(cargo)
        .args(["build", "--quiet", "--release", "--locked", "--target", TARGET])
        .args(packages)
        .status()?;
    if !status.success() {
        return Err("the engine did not build".into());
    }
    let folder = Path::new("target").join(TARGET).join("release");
    let built = |module: &str| files::read(&folder.join(module).with_extension("wasm"));
    bind(PAGE, built(PAGE)?)?;
    for module in OF_THE_WORKERS {
        keep(module, "wasm", &built(module)?)?;
    }
    keep("zstd", "wasm", &packages::zstd_decoder()?)
}

fn bind(module: &str, code: Vec<u8>) -> Result<()> {
    let mut bound = Bindgen::new()
        .input_bytes(module, code)
        .web(true)?
        .typescript(true)
        .omit_default_module_path(true)
        .remove_name_section(true)
        .remove_producers_section(true)
        .generate_output()?;
    keep(module, "wasm", &bound.wasm_mut().emit_wasm())?;
    keep(module, "js", bound.js().as_bytes())?;
    keep(module, "d.ts", bound.ts().unwrap_or_default().as_bytes())
}

fn keep(module: &str, ending: &str, contents: &[u8]) -> Result<()> {
    let file = Path::new(USED_FROM).join(module).with_extension(ending);
    println!("{} is ready: {} KB", file.display(), contents.len().div_ceil(1024));
    files::write_if_new(&file, contents)
}
