use std::path::Path;

use common::files::TOOLS_CACHE;
use serde_json::json;

use crate::files::{self, Result};
use crate::hash;

const PAGES: [&str; 2] = ["index.html", "docs.html"];
const HEADERS: &str = "_headers";
const TOOLS: [&str; 2] = ["clang", "clangd"];
const WORKER: &str = include_str!("../../../src/workers/offline.sw.js");
const RETIRED: &str = include_str!("../../../src/workers/retired.sw.js");

#[derive(Clone, Copy)]
pub(crate) enum Offline {
    Works,
    Retired,
}

pub(crate) fn finish(dist: &Path, offline: Offline) -> Result<()> {
    let worker = match offline {
        Offline::Works => service_worker(dist)?,
        Offline::Retired => RETIRED.into(),
    };
    files::write(&dist.join("sw.js"), worker.as_bytes())
}

fn service_worker(dist: &Path) -> Result<String> {
    let mut files: Vec<_> = files::names(&dist.join("assets"))?.iter().map(|name| format!("/assets/{name}")).collect();
    let mut tools = Vec::new();
    for folder in TOOLS {
        for version in files::names(&dist.join(folder))? {
            for name in files::names(&dist.join(folder).join(&version))? {
                let path = format!("/{folder}/{version}/{name}");
                match path.strip_suffix(".bin") {
                    Some(unpacked) => tools.push(unpacked.to_owned()),
                    None if name.ends_with("wasm") => tools.push(path),
                    None if name.ends_with("js") => files.push(path),
                    None => {}
                }
            }
        }
    }
    let mut contents = vec![WORKER.to_owned(), files.join("\n"), tools.join("\n")];
    for name in PAGES.into_iter().chain([HEADERS]) {
        contents.push(files::read_text(&dist.join(name))?);
    }
    let version = hash::short(&contents.iter().map(String::as_str).collect::<Vec<_>>());
    let site = json!({ "version": version, "files": files, "tools": tools, "toolsCache": TOOLS_CACHE });
    Ok(format!("const SITE = {site};\n{WORKER}"))
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;
    use crate::files::WorkFolder;

    fn built() -> WorkFolder {
        let dist = WorkFolder::new().unwrap();
        let others = ["assets/index-1.js", "assets/page-1.wasm", "clang/22/LICENSE.txt"];
        let tools = ["clang/22/clang.wasm", "clang/22/clang-data.wasm.bin", "clangd/23/clangd.mjs"];
        for file in PAGES.into_iter().chain([HEADERS]).chain(others).chain(tools) {
            files::write(&dist.join(file), b"").unwrap();
        }
        dist
    }

    fn site(dist: &WorkFolder) -> Value {
        finish(dist.as_ref(), Offline::Works).unwrap();
        let worker = files::read_text(&dist.join("sw.js")).unwrap();
        let (site, code) = worker.strip_prefix("const SITE = ").unwrap().split_once(";\n").unwrap();
        assert_eq!(code, WORKER);
        serde_json::from_str(site).unwrap()
    }

    #[test]
    fn the_service_worker_knows_each_file_that_the_site_and_the_compiler_load() {
        let site = site(&built());
        assert_eq!(site["files"], json!(["/assets/index-1.js", "/assets/page-1.wasm", "/clangd/23/clangd.mjs"]));
        assert_eq!(site["tools"], json!(["/clang/22/clang-data.wasm", "/clang/22/clang.wasm"]));
        assert_eq!(site["toolsCache"], TOOLS_CACHE);
    }

    #[test]
    fn a_site_gets_another_version_only_when_something_in_it_changes() {
        let dist = built();
        let mut versions = vec![site(&dist)["version"].clone()];
        assert_eq!(site(&dist)["version"], versions[0]);
        for changed in ["docs.html", HEADERS, "assets/docs-2.js", "clang/22/b.wasm.bin"] {
            files::write(&dist.join(changed), b"changed").unwrap();
            let version = site(&dist)["version"].clone();
            assert!(!versions.contains(&version), "{changed}");
            versions.push(version);
        }
    }

    #[test]
    fn offline_use_can_be_taken_back_from_every_browser() {
        let dist = built();
        finish(dist.as_ref(), Offline::Retired).unwrap();
        assert_eq!(files::read_text(&dist.join("sw.js")).unwrap(), RETIRED);
        assert!(RETIRED.contains("registration.unregister()"));
    }
}
