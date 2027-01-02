#![forbid(unsafe_code)]

mod clang;
mod commands;
mod engine;
mod fetch;
mod files;
mod folder;
mod hash;
mod icons;
mod jobs;
mod libraries;
mod offline;
mod pack;
mod packages;
mod parity;
mod parts;
mod pb_ds;
mod precompiled;
mod profile;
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

const USAGE: &str = "cargo site engine   builds the pages and the engine, which is all that the tests in Node need
cargo site prepare  makes every file that the site needs next to its own code
cargo site probe    builds what the tests in a browser call
cargo site finish   adds to dist/ what depends on everything in it
cargo site retire   does the same, but switches offline use off in every browser
cargo site record   writes down what GCC does with the named programs in parity/, or with all of them
cargo site profile  writes down which functions of Clang the programs of this repository use";

fn run(arguments: &[&str]) -> Result<()> {
    env::set_current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))?;
    match arguments {
        ["engine"] => {
            Sources::find()?.write_pages_and_constants()?;
            engine::build()
        }
        ["prepare"] => {
            let sources = Sources::find()?;
            sources.write_pages_and_constants()?;
            sources.prepare()
        }
        ["probe"] => engine::build_probe(),
        ["finish"] => offline::finish(Path::new("dist"), Offline::Works),
        ["retire"] => offline::finish(Path::new("dist"), Offline::Retired),
        ["record", names @ ..] => parity::record(names),
        ["profile"] => Sources::find()?.record_profile(),
        _ => Err(USAGE.into()),
    }
}

fn main() -> ExitCode {
    let arguments: Vec<_> = env::args().skip(1).collect();
    match run(&arguments.iter().map(String::as_str).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}
