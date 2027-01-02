use std::env;
use std::path::Path;
use std::process::Command;

use serde_json::Value;
use wasm_bindgen_cli_support::Bindgen;

use crate::files::{self, Result};
use crate::jobs::Once;
use crate::{icons, packages};

const TARGET: &str = "wasm32-unknown-unknown";
const PAGE: &str = "page";
const FOR_TESTS: &str = "probe";
const MODULES: [&str; 5] = [PAGE, FOR_TESTS, "runner", "builder", "zstd"];
const USED_FROM: &str = "src/engine";

static BUILT: Once<()> = Once::new();

pub(crate) fn share(constants: &[(&str, Value)]) -> Result<()> {
    let lines: Vec<_> = constants.iter().map(|(name, value)| format!("export const {name} = {value};\n")).collect();
    files::write_if_new(&Path::new(USED_FROM).join("constants.js"), lines.concat().as_bytes())
}

pub(crate) fn build() -> Result<()> {
    BUILT.get(build_now).copied()
}

fn build_now() -> Result<()> {
    let [page, runner, builder] = compile([PAGE, "runner", "builder"])?;
    bind(PAGE, page)?;
    keep("runner", "wasm", &runner)?;
    keep("builder", "wasm", &builder)?;
    keep("zstd", "wasm", &packages::zstd_decoder()?)?;
    keep("icons", "ttf", &icons::font()?)?;
    remove_old_files(Path::new(USED_FROM))
}

pub(crate) fn build_probe() -> Result<()> {
    let [probe] = compile([FOR_TESTS])?;
    bind(FOR_TESTS, probe)
}

fn compile<const COUNT: usize>(modules: [&str; COUNT]) -> Result<[Vec<u8>; COUNT]> {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(cargo)
        .args(["build", "--quiet", "--release", "--locked", "--target", TARGET])
        .args(modules.iter().flat_map(|module| ["--package", module]))
        .status()?;
    if !status.success() {
        return Err("the engine did not build".into());
    }
    let folder = Path::new("target").join(TARGET).join("release");
    let mut built = modules.map(|_| Vec::new());
    for (code, module) in built.iter_mut().zip(modules) {
        *code = files::read(&folder.join(module).with_extension("wasm"))?;
    }
    Ok(built)
}

fn bind(module: &str, code: Vec<u8>) -> Result<()> {
    let mut bound = Bindgen::new()
        .input_bytes(module, code)
        .web(true)?
        .typescript(false)
        .reset_state_function(true)
        .omit_default_module_path(true)
        .remove_name_section(true)
        .remove_producers_section(true)
        .generate_output()?;
    keep(module, "wasm", &bound.wasm_mut().emit_wasm())?;
    keep(module, "js", bound.js().as_bytes())
}

fn keep(module: &str, ending: &str, contents: &[u8]) -> Result<()> {
    let file = Path::new(USED_FROM).join(module).with_extension(ending);
    println!("{} is ready: {} KB", file.display(), contents.len().div_ceil(1024));
    files::write_if_new(&file, contents)
}

fn remove_old_files(folder: &Path) -> Result<()> {
    for name in files::names(folder)? {
        let is_old = match name.split_once('.') {
            Some((module, "wasm")) => !MODULES.contains(&module),
            Some((_, "d.ts")) => true,
            _ => false,
        };
        if is_old {
            files::remove(&folder.join(name))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::WorkFolder;

    #[test]
    fn what_only_an_earlier_version_made_is_removed_and_nothing_else() {
        let folder = WorkFolder::new().unwrap();
        for name in ["engine.wasm", "page.d.ts", "page.js", "page.wasm", "probe.wasm", "written.js", "zstd.wasm"] {
            files::write(&folder.join(name), b"").unwrap();
        }
        remove_old_files(folder.as_ref()).unwrap();
        let left = files::names(folder.as_ref()).unwrap();
        assert_eq!(left, ["page.js", "page.wasm", "probe.wasm", "written.js", "zstd.wasm"]);
    }
}
