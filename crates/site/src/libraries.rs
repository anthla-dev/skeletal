use std::process::Command;

use crate::files::{self, Result, WorkFolder};
use crate::recipe::{Made, Recipe};
use crate::{clang, commands, fetch};

pub(crate) struct Set {
    name: &'static str,
    url: &'static str,
    sha256: &'static str,
    folder: &'static str,
    libraries: &'static [&'static str],
}

pub(crate) const PLAIN: Set = Set {
    name: "plain",
    url: "https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-32/wasi-sysroot-32.0.tar.gz",
    sha256: "f2537f6e5804f7f24e32dd140e9371e9670a9fd2646b6a813ddb896b29954b12",
    folder: "wasi-sysroot-32.0/lib/wasm32-wasip1/",
    libraries: &["libc++.a", "libc++abi.a"],
};

pub(crate) const EXCEPTIONS: Set = Set {
    name: "exceptions",
    url: "https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-34/wasi-sysroot-34.0.tar.gz",
    sha256: "9d813544eeebe38b7b8f2244ed591de46b6db812c6dd1a257ff9f0d2a905a2be",
    folder: "wasi-sysroot-34.0/lib/wasm32-wasip1/eh/",
    libraries: &["libc++.a", "libc++abi.a", "libunwind.a"],
};

const LIBRARY: &str = "library.a";
const STRIPPED: &str = "-";
const STRIP: [&str; 4] = ["--strip-debug", LIBRARY, "-o", STRIPPED];

impl Set {
    pub(crate) fn recipe(&'static self, clang: &str) -> Recipe<'static> {
        let recipe = [&[clang, self.sha256, self.folder], &STRIP[..]].concat();
        Recipe::several(self.libraries.iter().map(|name| Made::from(name, &recipe)).collect(), || self.make())
    }

    fn make(&self) -> Result<Vec<Vec<u8>>> {
        let work = WorkFolder::new(self.name)?;
        files::write(&work.join("sysroot.tar.gz"), &fetch::download(self.url, self.sha256)?)?;
        let paths = self.libraries.iter().map(|name| [self.folder, name].concat());
        let unpack = ["-xzf", "sysroot.tar.gz"];
        commands::output(Command::new("tar").current_dir(&work).args(unpack).args(paths.clone()))?;
        let strip =
            |path: String| clang::run("strip", &STRIP, &[(LIBRARY, &files::read(&work.join(&path))?)], STRIPPED);
        paths.map(strip).collect()
    }
}
