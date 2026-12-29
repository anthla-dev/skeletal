use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use toolchain::PB_DS;

use crate::commands;
use crate::fetch::{self, PAUSE};
use crate::files::{self, Result, WorkFolder};
use crate::recipe::{Made, Recipe};

const GCC: &str = "https://github.com/gcc-mirror/gcc.git";
const GCC_14_2: &str = "04696df09633baf97cdbbdd6e9929b9d472161d3";
const HEADERS: &str = "libstdc++-v3/include/";
const NEEDED_HEADERS: [&str; 2] = ["ext/pb_ds/", "ext/typelist.h"];
const LICENSES: [&str; 2] = ["COPYING3", "COPYING.RUNTIME"];
const STAND_INS: &str = "cpp/pb_ds";

pub(crate) fn recipe() -> Result<Recipe<'static>> {
    let stand_ins = files::tree(Path::new(STAND_INS), |_| true)?;
    let ours = String::from_utf8(toolchain::bundle(&stand_ins)?)?;
    Ok(Recipe::new(Made::folder(PB_DS, &[GCC_14_2, &ours]), || {
        let mut files = fetch::retry(GCC, PAUSE, download)?;
        files.extend(stand_ins);
        Ok(toolchain::bundle(&files)?)
    }))
}

fn download() -> Result<BTreeMap<String, Vec<u8>>> {
    let work = WorkFolder::new()?;
    let git = |args: &str| {
        let settings = ["-c", "core.autocrlf=false", "-c", "gc.auto=0"];
        commands::output(Command::new("git").arg("-C").arg(work.as_ref()).args(settings).args(args.split(' ')))
    };
    let wanted = NEEDED_HEADERS.map(|path| format!("/{HEADERS}{path}")).into_iter();
    let wanted = wanted.chain(LICENSES.map(|name| format!("/{name}"))).collect::<Vec<_>>().join(" ");
    git("init --quiet")?;
    git(&format!("remote add origin {GCC}"))?;
    git(&format!("fetch --quiet --depth=1 --filter=blob:none origin {GCC_14_2}"))?;
    git(&format!("sparse-checkout set --no-cone {wanted}"))?;
    git(&format!("checkout --quiet {GCC_14_2}"))?;
    let files = files::tree(work.as_ref(), |path| !path.starts_with(".git/"))?;
    Ok(files.into_iter().map(|(path, contents)| (path.replacen(HEADERS, "", 1), contents)).collect())
}
