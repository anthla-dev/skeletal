use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::{Map, Value, json};

use crate::commands;
use crate::fetch::{self, PAUSE};
use crate::files::{self, Result, WorkFolder};
use crate::hash;
use crate::recipe::{Made, Recipe};

const NAME: &str = "pb_ds.json";
const GCC: &str = "https://github.com/gcc-mirror/gcc.git";
const GCC_14_2: &str = "04696df09633baf97cdbbdd6e9929b9d472161d3";
const FOLDER: &str = "libstdc++-v3/include/ext";
const LICENSES: [&str; 2] = ["COPYING3", "COPYING.RUNTIME"];
const STAND_INS: &str = "cpp/pb_ds";
const EXT: &str = "ext";

pub(crate) fn recipe() -> Result<Recipe<'static>> {
    let stand_ins = tree(Path::new(STAND_INS))?;
    let file = hash::named(NAME, &[&json!([GCC_14_2, stand_ins]).to_string()]);
    Ok(Recipe::new(Made { name: NAME.into(), file }, || {
        let (theirs, licenses) = fetch::retry(GCC, PAUSE, download)?;
        Ok(serde_json::to_vec(&together(theirs, licenses, stand_ins))?)
    }))
}

fn together(theirs: Map<String, Value>, licenses: Map<String, Value>, mut stand_ins: Map<String, Value>) -> Value {
    let mut ext = theirs;
    if let Some(Value::Object(ours)) = stand_ins.remove(EXT) {
        ext.extend(ours);
    }
    stand_ins.insert(EXT.into(), ext.into());
    stand_ins.extend(licenses);
    stand_ins.into()
}

fn download() -> Result<(Map<String, Value>, Map<String, Value>)> {
    let work = WorkFolder::new("pb_ds")?;
    let git = |args: &str| {
        let settings = ["-c", "core.autocrlf=false", "-c", "gc.auto=0"];
        commands::output(Command::new("git").arg("-C").arg(work.as_ref()).args(settings).args(args.split(' ')))
    };
    let licenses = LICENSES.map(|name| format!("/{name}")).join(" ");
    git("init --quiet")?;
    git(&format!("remote add origin {GCC}"))?;
    git(&format!("fetch --quiet --depth=1 --filter=blob:none origin {GCC_14_2}"))?;
    git(&format!("sparse-checkout set --no-cone /{FOLDER}/pb_ds/ /{FOLDER}/typelist.h {licenses}"))?;
    git(&format!("checkout --quiet {GCC_14_2}"))?;
    let license = |name: &str| Ok((name.into(), files::read_text(&work.join(name))?.into()));
    Ok((tree(&work.join(FOLDER))?, LICENSES.into_iter().map(license).collect::<Result<_>>()?))
}

fn tree(folder: &Path) -> Result<Map<String, Value>> {
    let entry = |name: String| {
        let path = folder.join(&name);
        let contents =
            if fs::metadata(&path)?.is_dir() { tree(&path)?.into() } else { files::read_text(&path)?.into() };
        Ok((name, contents))
    };
    files::names(folder)?.into_iter().map(entry).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object(value: Value) -> Map<String, Value> {
        serde_json::from_value(value).unwrap()
    }

    #[test]
    fn our_stand_ins_go_next_to_the_headers_of_gcc_and_replace_the_same_ones() {
        let theirs = object(json!({ "typelist.h": "theirs", "numeric_traits.h": "theirs", "pb_ds": { "a.hpp": "a" } }));
        let ours = object(json!({ "bits": { "extc++.h": "ours" }, "ext": { "numeric_traits.h": "ours" } }));
        assert_eq!(
            together(theirs, object(json!({ "COPYING3": "GPL" })), ours),
            json!({
                "COPYING3": "GPL",
                "bits": { "extc++.h": "ours" },
                "ext": { "typelist.h": "theirs", "numeric_traits.h": "ours", "pb_ds": { "a.hpp": "a" } },
            })
        );
    }
}
