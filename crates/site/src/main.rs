#![forbid(unsafe_code)]

mod clang;
mod commands;
mod engine;
mod fetch;
mod files;
mod folder;
mod hash;
mod jobs;
mod libraries;
mod offline;
mod pack;
mod packages;
mod pb_ds;
mod precompiled;
mod recipe;
mod site_headers;
mod system_files;
mod testlib;
mod tools;

use std::env;
use std::path::Path;
use std::process::ExitCode;

use crate::files::Result;
use crate::offline::Offline;
use crate::tools::Sources;

const USAGE: &str = "cargo site engine   builds the engine, which the tests in Node need
cargo site docs     writes the documentation page
cargo site prepare  makes every file that the site needs next to its own code
cargo site probe    builds what the tests in a browser call
cargo site finish   adds to dist/ what depends on everything in it
cargo site retire   does the same, but switches offline use off in every browser";

fn run(command: Option<&str>) -> Result<()> {
    env::set_current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))?;
    match command {
        Some("engine") => {
            Sources::find()?.describe()?;
            engine::build()
        }
        Some("docs") => Sources::find()?.document(),
        Some("prepare") => {
            let sources = Sources::find()?;
            sources.describe()?;
            sources.document()?;
            sources.prepare()
        }
        Some("probe") => engine::build_probe(),
        Some("finish") => offline::finish(Path::new("dist"), Offline::Works),
        Some("retire") => offline::finish(Path::new("dist"), Offline::Retired),
        _ => Err(USAGE.into()),
    }
}

fn main() -> ExitCode {
    match run(env::args().nth(1).as_deref()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}
