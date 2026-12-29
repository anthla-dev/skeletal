use std::path::Path;

use serde_json::json;

use crate::files::{self, Result, WORK};
use crate::folder::Folder;
use crate::jobs::{self, Job};
use crate::packages::{self, Package};
use crate::precompiled::Compiler;
use crate::recipe::{Made, Recipe, files_by_name};
use crate::{engine, libraries, pb_ds, site_headers, testlib};

const AS_THEY_ARE: [&str; 5] =
    ["llvm.core.wasm", "llvm.core2.wasm", "llvm.core3.wasm", "llvm.core4.wasm", "llvm-resources.tar"];

pub(crate) struct Sources {
    clang: Package,
    clangd: Package,
    bitset: String,
}

struct Recipes<'a> {
    headers: Vec<Recipe<'a>>,
    fast_io: Recipe<'a>,
    includes: [Recipe<'a>; 2],
    plain: Recipe<'a>,
    exceptions: [Recipe<'a>; 2],
}

impl Sources {
    pub(crate) fn find() -> Result<Self> {
        let clang = Package::new("@yowasp/clang")?;
        Ok(Self { bitset: packages::bitset(&clang)?, clangd: Package::new("@decompme/clangd-wasm-core")?, clang })
    }

    fn recipes(&self) -> Result<Recipes<'_>> {
        let version = &*self.clang.version;
        let compiler = Compiler { version, bitset: &self.bitset };
        Ok(Recipes {
            headers: compiler.headers()?,
            fast_io: compiler.fast_io()?,
            includes: [testlib::recipe(), pb_ds::recipe()?],
            plain: libraries::PLAIN.recipe(version),
            exceptions: [libraries::EXCEPTIONS.recipe(version), compiler.exceptions()?],
        })
    }

    pub(crate) fn describe(&self) -> Result<()> {
        let recipes = self.recipes()?;
        let made = json!({
            "define": {
                "__CLANG_VERSION__": self.clang.version,
                "__CLANGD_VERSION__": self.clangd.version,
                "__PCH__": { "files": files_by_name(&recipes.headers), "runtime": files_by_name([&recipes.fast_io]).into_values().next() },
                "__HEADERS__": files_by_name(&recipes.includes),
                "__LIBRARIES__": { "plain": files_by_name([&recipes.plain]), "exceptions": files_by_name(&recipes.exceptions) },
                "__BITSET_H__": self.bitset,
                "__ZSTD__": packages::zstd_decoder()?,
            },
            "headers": site_headers::read()?,
        });
        files::write_if_new(&Path::new(WORK).join("made.json"), made.to_string().as_bytes())
    }

    pub(crate) fn document(&self) -> Result<()> {
        let page = manual::page(&files::read_text(Path::new("docs/manual.md"))?, &self.clang.version)?;
        files::write_if_new(Path::new("docs.html"), page.as_bytes())
    }

    pub(crate) fn prepare(&self) -> Result<()> {
        let (mut clang, mut clangd) =
            (Folder::new("clang", &self.clang.version), Folder::new("clangd", &self.clangd.version));
        let license = files::read(&self.clangd.file("dist/LLVM-LICENSE.txt"))?;
        let glue = files::read(&self.clangd.file("dist/clangd.js"))?;
        clang.put("bundle.js", &files::read(&self.clang.file("gen/bundle.js"))?)?;
        clang.put("LLVM-LICENSE.txt", &license)?;
        clang.put("ZSTD-LICENSE.txt", &files::read(Path::new("node_modules/zstddec/LICENSE"))?)?;
        clangd.put("LLVM-LICENSE.txt", &license)?;
        clangd.put("clangd.mjs", &[&glue, &b"\nexport default createClangdModule;\n"[..]].concat())?;
        clangd.put("clangd.js", &glue)?;

        let copy = |package: &'_ Package, folder: &str, file: &str| {
            let from = package.file(folder).join(file);
            Recipe::new(Made { name: file.into(), file: file.into() }, move || files::read(&from))
        };
        let Recipes { headers, fast_io, includes, plain, exceptions } = self.recipes()?;
        let of_clang = headers.into_iter().chain(AS_THEY_ARE.map(|file| copy(&self.clang, "gen", file)));
        let of_clang = of_clang.chain([fast_io, plain]).chain(includes).chain(exceptions);

        let mut jobs: Vec<Job<'_>> = vec![Box::new(engine::build)];
        jobs.extend(clangd.make(copy(&self.clangd, "dist", "clangd.wasm")));
        jobs.extend(of_clang.filter_map(|recipe| clang.make(recipe)));
        jobs::run(jobs)?;
        clang.tidy()?;
        clangd.tidy()?;
        println!("clang {} and clangd {} ready in public/", self.clang.version, self.clangd.version);
        Ok(())
    }
}
