use std::process::Command;

use toolchain::{LIBRARIES, LIBRARIES_WITH_EXCEPTIONS, Order};

use crate::clang::Clang;
use crate::files::{self, Result, WorkFolder};
use crate::recipe::{Made, Recipe};
use crate::{commands, fetch};

pub(crate) struct Set {
    url: &'static str,
    sha256: &'static str,
    folder: &'static str,
    libraries: &'static [&'static str],
}

const PLAIN: Set = Set {
    url: "https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-32/wasi-sysroot-32.0.tar.gz",
    sha256: "f2537f6e5804f7f24e32dd140e9371e9670a9fd2646b6a813ddb896b29954b12",
    folder: "wasi-sysroot-32.0/lib/wasm32-wasip1/",
    libraries: &LIBRARIES,
};

const EXCEPTIONS: Set = Set {
    url: "https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-34/wasi-sysroot-34.0.tar.gz",
    sha256: "9d813544eeebe38b7b8f2244ed591de46b6db812c6dd1a257ff9f0d2a905a2be",
    folder: "wasi-sysroot-34.0/lib/wasm32-wasip1/eh/",
    libraries: &LIBRARIES_WITH_EXCEPTIONS,
};

const STRIPPED: &str = "-";
const STRIP: [&str; 4] = ["strip", "--strip-debug", "-o", STRIPPED];

pub(crate) fn recipes(clang: &Clang) -> [Recipe<'_>; 2] {
    [&PLAIN, &EXCEPTIONS].map(|set| set.recipe(clang))
}

impl Set {
    fn recipe<'a>(&'static self, clang: &'a Clang) -> Recipe<'a> {
        let recipe = [&[clang.version(), self.sha256, self.folder], &STRIP[..]].concat();
        let made = self.libraries.iter().map(|name| Made::from(name, &recipe)).collect();
        Recipe::several(made, || self.make(clang))
    }

    fn make(&self, clang: &Clang) -> Result<Vec<Vec<u8>>> {
        let work = WorkFolder::new()?;
        files::write(&work.join("sysroot.tar.gz"), &fetch::download(self.url, self.sha256)?)?;
        let file_name = |path: &'static str| path.rsplit_once('/').map_or(path, |(_, name)| name);
        let paths: Vec<_> = self.libraries.iter().map(|path| [self.folder, file_name(path)].concat()).collect();
        let unpack = ["-xzf", "sysroot.tar.gz"];
        commands::output(Command::new("tar").current_dir(&work).args(unpack).args(&paths))?;
        let libraries = paths.iter().map(|path| files::read(&work.join(path))).collect::<Result<Vec<_>>>()?;
        let given = self.libraries.iter().copied().zip(libraries.iter().map(Vec::as_slice)).collect::<Vec<_>>();
        let strip = |path: &&str| Order::Tool {
            args: STRIP.iter().chain([path]).map(|&word| word.into()).collect(),
            made: STRIPPED.into(),
        };
        clang.run(&self.libraries.iter().map(strip).collect::<Vec<_>>(), &given)
    }
}
