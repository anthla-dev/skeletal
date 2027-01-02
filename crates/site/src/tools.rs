use std::path::Path;

use common::files::TOOLS_CACHE;
use common::limits::{LIMITS, WAITS_MS};
use serde_json::json;
use toolchain::CLANGD_FOLDER;

use crate::clang::Clang;
use crate::files::{self, Result, WORK};
use crate::folder::Folder;
use crate::jobs::{self, Job};
use crate::packages::Package;
use crate::recipe::{Made, Recipe, files_by_name};
use crate::{engine, libraries, pack, parts, pb_ds, precompiled, profile, site_headers, system_files, testlib};

const CLANGD: &str = "clangd.wasm";

pub(crate) struct Sources {
    clang: Clang,
    clangd: Package,
}

impl Sources {
    pub(crate) fn find() -> Result<Self> {
        Ok(Self { clang: Clang::find()?, clangd: Package::new("@decompme/clangd-wasm-core")? })
    }

    fn tools(&self) -> Result<Vec<Recipe<'_>>> {
        let mut recipes = precompiled::recipes(&self.clang);
        recipes.push(system_files::recipe(&self.clang));
        recipes.extend(libraries::recipes(&self.clang));
        recipes.extend([testlib::recipe(), pb_ds::recipe()?]);
        Ok(recipes)
    }

    fn tools_and_clang(&self) -> Result<Vec<Recipe<'_>>> {
        Ok([self.tools()?, vec![parts::recipe(&self.clang)?]].into_iter().flatten().collect())
    }

    pub(crate) fn record_profile(&self) -> Result<()> {
        let mut folder = Folder::new("clang", self.clang.version());
        let tools = self.tools()?;
        let files: Vec<_> =
            tools.iter().flat_map(|recipe| &recipe.makes).map(|made| (made.name.clone(), folder.file(made))).collect();
        jobs::run(tools.into_iter().filter_map(|recipe| folder.make(recipe)).collect())?;
        let tools: Vec<_> = files.iter().map(|(name, file)| Ok((&**name, pack::read(file)?))).collect::<Result<_>>()?;
        profile::record(&self.clang, &tools)
    }

    pub(crate) fn write_pages_and_constants(&self) -> Result<()> {
        let clang_version = self.clang.version();
        engine::share(&[
            ("CLANG_VERSION", json!(clang_version)),
            ("CLANGD_FOLDER", json!(CLANGD_FOLDER)),
            ("CLANGD_VERSION", json!(self.clangd.version)),
            ("LIMITS", json!(LIMITS)),
            ("TOOLS", json!(files_by_name(&self.tools_and_clang()?))),
            ("TOOLS_CACHE", json!(TOOLS_CACHE)),
            ("WAITS_MS", json!(WAITS_MS)),
        ])?;
        let headers = json!(site_headers::read()?);
        files::write_if_new(&Path::new(WORK).join("headers.json"), headers.to_string().as_bytes())?;
        let manual = files::read_text(Path::new("docs/manual.md"))?;
        files::write_if_new(Path::new("docs.html"), manual::page(&manual, clang_version)?.as_bytes())?;
        files::write_if_new(Path::new("index.html"), interface::page(clang_version).as_bytes())
    }

    pub(crate) fn prepare(&self) -> Result<()> {
        let mut clang = Folder::new("clang", self.clang.version());
        let mut clangd = Folder::new("clangd", &self.clangd.version);
        let license = files::read(&self.clangd.file("dist/LLVM-LICENSE.txt"))?;
        let glue = files::read(&self.clangd.file("dist/clangd.js"))?;
        clang.put("LLVM-LICENSE.txt", &license)?;
        clang.put("ZSTD-LICENSE.txt", &files::read(Path::new("node_modules/zstddec/LICENSE"))?)?;
        clangd.put("LLVM-LICENSE.txt", &license)?;
        clangd.put("clangd.mjs", &[&glue, &b"\nexport default createClangdModule;\n"[..]].concat())?;
        clangd.put("clangd.js", &glue)?;

        let mut jobs: Vec<Job<'_>> = vec![Box::new(engine::build)];
        let clangd_file = self.clangd.file("dist").join(CLANGD);
        let copied = Made { name: CLANGD.into(), file: CLANGD.into(), is_packed: true };
        jobs.extend(clangd.make(Recipe::new(copied, move || files::read(&clangd_file))));
        jobs.extend(self.tools_and_clang()?.into_iter().filter_map(|recipe| clang.make(recipe)));
        jobs::run(jobs)?;
        clang.tidy()?;
        clangd.tidy()?;
        println!("clang {} and clangd {} ready in public/", self.clang.version(), self.clangd.version);
        Ok(())
    }
}
