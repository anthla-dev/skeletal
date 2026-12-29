use common::files::SOURCE;
use source::Standard;

use crate::driver::{Command, DRIVER};
use crate::tools::{EXCEPTIONS, FAST_IO, LIBRARIES, LIBRARIES_WITH_EXCEPTIONS, PB_DS, STANDARD_HEADERS, SYSTEM};

pub const CLANGD_FOLDER: &str = "/work";

pub(crate) const PROGRAM: &str = "main.wasm";
pub(crate) const NOT_OPTIMIZED: &str = "-disable-llvm-passes";

const FAST_IO_SOURCE: (&str, &str) = ("fast-io.cpp", include_str!("../../../cpp/fast-io.cpp"));
const EXCEPTIONS_SOURCE: (&str, &str) = ("exceptions.cpp", include_str!("../../../cpp/exceptions.cpp"));

const WARNINGS: [&str; 4] = ["-Wall", "-Wextra", "-Wno-vla-cxx-extension", "-DONLINE_JUDGE"];
const LINE_NUMBERS: [&str; 2] = ["-gdwarf-4", "-gline-tables-only"];
const WITHOUT_EXCEPTIONS: [&str; 1] = ["-fno-exceptions"];
const WITH_EXCEPTIONS: [&str; 3] = ["-fwasm-exceptions", "-mllvm", "-wasm-use-legacy-eh=false"];

const READS: &str = "_ZNSt3__213basic_istreamIcNS_11char_traitsIcEEErsER";
const READ_TYPES: [&str; 9] = ["s", "t", "i", "j", "l", "m", "x", "y", "d"];
const WRITES: &str = "_ZNSt3__213basic_ostreamIcNS_11char_traitsIcEEElsE";
const WRITE_TYPES: [&str; 11] = ["s", "t", "i", "j", "l", "m", "x", "y", "f", "d", "e"];
const SYNC: &str = "_ZNSt3__28ios_base15sync_with_stdioEb";

const LINK_EXCEPTIONS: [&str; 6] = [
    EXCEPTIONS,
    "-Wl,--wrap=__main_void",
    "-lunwind",
    "-Wl,-mllvm,-exception-model=wasm",
    "-Wl,-mllvm,-wasm-enable-eh",
    "-Wl,-mllvm,-wasm-use-legacy-eh=false",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Dialect {
    pub(crate) standard: Standard,
    pub(crate) exceptions: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    pub name: &'static str,
    pub args: Command,
    pub source: Option<(&'static str, &'static str)>,
}

fn command<'a>(parts: &[&[&'a str]]) -> Command {
    [DRIVER].iter().chain(parts.iter().copied().flatten()).map(|&word: &&'a str| word.into()).collect()
}

fn wrapped() -> impl Iterator<Item = String> {
    let reads = READ_TYPES.map(|kind| format!("{READS}{kind}"));
    let writes = WRITE_TYPES.map(|kind| format!("{WRITES}{kind}"));
    reads.into_iter().chain(writes).chain([SYNC.into()]).map(|symbol| format!("-Wl,--wrap={symbol}"))
}

fn folder(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

impl Dialect {
    pub(crate) const ALL: [Self; 4] = [
        Self { standard: Standard::Cpp23, exceptions: false },
        Self { standard: Standard::Cpp23, exceptions: true },
        Self { standard: Standard::Cpp20, exceptions: false },
        Self { standard: Standard::Cpp20, exceptions: true },
    ];

    pub(crate) const fn header(self) -> &'static str {
        match (self.standard, self.exceptions) {
            (Standard::Cpp20, false) => "usr/c++20.pch",
            (Standard::Cpp20, true) => "usr/c++20-exceptions.pch",
            (Standard::Cpp23, false) => "usr/c++23.pch",
            (Standard::Cpp23, true) => "usr/c++23-exceptions.pch",
        }
    }

    pub(crate) const fn libraries(self) -> &'static [&'static str] {
        if self.exceptions { &LIBRARIES_WITH_EXCEPTIONS } else { &LIBRARIES }
    }

    const fn exception_flags(self) -> &'static [&'static str] {
        if self.exceptions { &WITH_EXCEPTIONS } else { &WITHOUT_EXCEPTIONS }
    }

    const fn standard_flag(self) -> &'static str {
        standard_flag(self.standard)
    }

    pub(crate) fn build(self) -> Command {
        let libraries = format!("-L{}", folder(self.libraries().first().copied().unwrap_or_default()));
        let compile = [SOURCE, "-o", PROGRAM, self.standard_flag(), "-O2", "-flto=thin"];
        let link = ["-I.", &libraries, "-lc-printscan-long-double", FAST_IO];
        let mut flags = command(&[&compile, &LINE_NUMBERS, &WARNINGS, self.exception_flags(), &link]);
        flags.extend(wrapped());
        if self.exceptions {
            flags.extend(LINK_EXCEPTIONS.map(String::from));
        }
        flags
    }

    pub(crate) fn check(self) -> Command {
        let check = [SOURCE, "-fsyntax-only", self.standard_flag(), "-O2"];
        command(&[&check, &WARNINGS, self.exception_flags(), &["-I."]])
    }

    fn precompiled(self) -> Piece {
        let compile = ["-x", "c++-header", STANDARD_HEADERS, "-o", self.header(), self.standard_flag(), "-O2"];
        let whole = ["-I.", "-fpch-instantiate-templates", "-Xclang", "-fno-pch-timestamp"];
        Piece { name: self.header(), args: command(&[&compile, self.exception_flags(), &whole]), source: None }
    }
}

const fn standard_flag(standard: Standard) -> &'static str {
    match standard {
        Standard::Cpp20 => "-std=c++20",
        Standard::Cpp23 => "-std=c++23",
    }
}

pub fn questions() -> Vec<Command> {
    Dialect::ALL.iter().flat_map(|dialect| [dialect.build(), dialect.check()]).collect()
}

pub fn pieces() -> Vec<Piece> {
    let object = |name: &'static str, source: (&'static str, &'static str), exceptions: &[&str]| Piece {
        name,
        args: command(&[&[source.0, "-o", name, "-c", "-O2", standard_flag(Standard::Cpp23)], exceptions]),
        source: Some(source),
    };
    let fast_io = object(FAST_IO, FAST_IO_SOURCE, &WITHOUT_EXCEPTIONS);
    let exceptions = object(EXCEPTIONS, EXCEPTIONS_SOURCE, &WITH_EXCEPTIONS);
    Dialect::ALL.map(Dialect::precompiled).into_iter().chain([fast_io, exceptions]).collect()
}

pub(crate) fn folder_of_headers(path: &str) -> [String; 2] {
    ["-isystem".into(), format!("/{path}")]
}

pub fn clangd(standard: Standard) -> Command {
    let here = format!("-I{CLANGD_FOLDER}");
    let file = format!("{CLANGD_FOLDER}/{SOURCE}");
    let folders = ["c++/v1", "", "wasm32-wasip1"].map(|name| format!("{SYSTEM}/include/{name}"));
    let mut flags =
        command(&[&["--target=wasm32-wasip1", standard_flag(standard), "-O2"], &WARNINGS, &WITH_EXCEPTIONS]);
    flags.extend([here, "-nostdinc".into()]);
    flags.extend([PB_DS.into()].into_iter().chain(folders).flat_map(|path: String| folder_of_headers(&path)));
    flags.extend(["-c".into(), file]);
    flags
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variable_length_arrays_are_allowed_after_every_other_warning_is_switched_on() {
        let position = |flag: &str| WARNINGS.iter().position(|warning| *warning == flag);
        assert!(position("-Wno-vla-cxx-extension") > position("-Wextra"));
    }

    #[test]
    fn a_program_with_exceptions_differs_only_where_it_has_to() {
        let dialect = |exceptions| Dialect { standard: Standard::Cpp23, exceptions };
        let (with, without) = (dialect(true).build(), dialect(false).build());
        let only_in = |some: &[String], others: &[String]| -> Vec<String> {
            some.iter().filter(|flag| !others.contains(flag)).cloned().collect()
        };
        assert_eq!(only_in(&without, &with), ["-fno-exceptions", "-Lusr/lib/plain"]);
        let more = [&WITH_EXCEPTIONS[..], &["-Lusr/lib/exceptions"], &LINK_EXCEPTIONS].concat();
        assert_eq!(only_in(&with, &without), more);
    }

    #[test]
    fn a_header_is_made_with_the_flags_that_a_program_is_compiled_with() {
        for dialect in Dialect::ALL {
            let (header, check) = (dialect.precompiled().args, dialect.check());
            for flag in [&[dialect.standard_flag(), "-O2", "-I."], dialect.exception_flags()].concat() {
                assert!(header.iter().any(|word| word == flag) && check.iter().any(|word| word == flag), "{flag}");
            }
        }
    }

    #[test]
    fn clangd_reads_the_same_headers_as_the_compiler() {
        let flags = clangd(Standard::Cpp20).join(" ");
        assert!(flags.starts_with("clang++ --target=wasm32-wasip1 -std=c++20 -O2 -Wall "));
        assert!(flags.ends_with(
            "-I/work -nostdinc -isystem /usr/gcc -isystem /usr/include/c++/v1 -isystem /usr/include/ \
             -isystem /usr/include/wasm32-wasip1 -c /work/main.cpp"
        ));
    }
}
