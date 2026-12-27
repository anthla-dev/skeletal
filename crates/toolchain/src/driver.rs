use std::collections::BTreeMap;

pub(crate) const DRIVER: &str = "clang++";
pub(crate) const COMPILER: &str = "-cc1";
pub(crate) const OBJECT: &str = "main.o";

const ONLY_SAY: &str = "-###";
pub(crate) const TEMPORARY: &str = "/tmp/";

pub type Command = Vec<String>;
pub type Answers = BTreeMap<String, Vec<Command>>;

pub(crate) fn asking(question: &[String]) -> Command {
    let mut command = question.to_vec();
    command.insert(1.min(command.len()), ONLY_SAY.into());
    command
}

pub(crate) fn answer_in(said: &str) -> Vec<Command> {
    let commands = said.lines().filter(|line| line.starts_with(" \"")).map(words);
    commands.map(|command| command.into_iter().map(with_steady_name).collect()).collect()
}

fn with_steady_name(word: String) -> String {
    if word.starts_with(TEMPORARY) { OBJECT.into() } else { word }
}

fn words(line: &str) -> Command {
    let mut words = Vec::new();
    let mut open: Option<String> = None;
    let mut letters = line.chars();
    while let Some(letter) = letters.next() {
        match (&mut open, letter) {
            (Some(word), '\\') => word.extend(letters.next()),
            (Some(_), '"') => words.extend(open.take()),
            (Some(word), letter) => word.push(letter),
            (None, '"') => open = Some(String::new()),
            (None, _) => {}
        }
    }
    let nameless = words.first().is_some_and(String::is_empty);
    words.split_off(usize::from(nameless))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAID: &str = r#"clang version 22.1.6 (https://codeberg.org/YoWASP/llvm-project a8982d3)
Target: wasm32-unknown-wasip1
InstalledDir:
 "" "clang++" "-cc1" "-D" "NAME=\"a \\ b\"" "-dumpdir" "" "-o" "/tmp/main-62bf3f.o" "-x" "c++" "main.cpp"
 "wasm-ld" "-m" "wasm32" "/tmp/main-62bf3f.o" "-o" "main.wasm"
"#;

    #[test]
    fn the_driver_says_what_it_would_run() {
        let answer = answer_in(SAID);
        let compile =
            ["clang++", "-cc1", "-D", r#"NAME="a \ b""#, "-dumpdir", "", "-o", "main.o", "-x", "c++", "main.cpp"];
        assert_eq!(answer, [compile.to_vec(), vec!["wasm-ld", "-m", "wasm32", "main.o", "-o", "main.wasm"]]);
        assert_eq!(answer_in("clang++: error: no input files\n"), Vec::<Command>::new());
    }

    #[test]
    fn it_is_asked_with_its_own_flags() {
        assert_eq!(asking(&["clang++".into(), "a.cpp".into()]), ["clang++", "-###", "a.cpp"]);
        assert_eq!(asking(&[]), ["-###"]);
    }
}
