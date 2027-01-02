use std::collections::BTreeMap;
use std::env;
use std::fs::File;
use std::path::Path;
use std::process::Command;
use std::sync::Mutex;

use explorer::on_codeforces;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize, Serializer as _};
use serde_json::Serializer;
use source::Standard;

use crate::commands;
use crate::files::{self, Result, WorkFolder};
use crate::jobs::{self, Job};

const LIST: &str = "parity/programs.json";
const RECORDED: &str = "parity/gcc.json";
const OPTIONS: [&str; 4] = ["-O2", "-w", "-DONLINE_JUDGE", "-static-libstdc++"];
const WITH_LIMITS: &str = r#"ulimit -c 0 -s 262144 -t 4; "$0"; exit $?"#;

#[derive(Debug, Deserialize)]
struct Program {
    name: String,
    std: Standard,
    inputs: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Recorded {
    gcc: String,
    runs: Vec<Run>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Run {
    ends: String,
    stdout: String,
}

fn read<T: DeserializeOwned>(file: &Path) -> Result<T> {
    Ok(serde_json::from_slice(&files::read(file)?)?)
}

fn run(program: &Path, input: &Path) -> Result<Run> {
    let mut command = Command::new("bash");
    let ran = commands::run(command.args(["-c", WITH_LIMITS]).arg(program).stdin(File::open(input)?))?;
    let ends = match ran.status.code().unwrap_or_default() {
        134 => "SIGABRT".into(),
        136 => "SIGFPE".into(),
        137 => "never".into(),
        139 => "SIGSEGV".into(),
        code => format!("exit {code}"),
    };
    Ok(Run { ends, stdout: String::from_utf8(ran.stdout)? })
}

impl Program {
    fn title(&self) -> String {
        format!("{} {}", self.name, self.std.name())
    }

    fn record(&self, work: &WorkFolder) -> Result<Recorded> {
        let version = on_codeforces(self.std).version;
        let variable = format!("GCC{}", version.split('.').next().unwrap_or_default());
        let gcc = env::var(&variable).map_err(|_| format!("set {variable} to g++ {version}, as on Codeforces"))?;
        let (built, input) = (work.join(&self.title()), work.join(&format!("{}.in", self.title())));
        let source = format!("parity/programs/{}.cpp", self.name);
        let standard = format!("-std={}", self.std.name());
        commands::output(Command::new(&gcc).arg(standard).args(OPTIONS).arg(source).arg("-o").arg(&built))?;
        let run = |text: &String| files::write(&input, text.as_bytes()).and_then(|()| run(&built, &input));
        Ok(Recorded {
            gcc: String::from_utf8(commands::output(Command::new(&gcc).arg("-dumpfullversion"))?)?.trim().into(),
            runs: self.inputs.iter().map(run).collect::<Result<_>>()?,
        })
    }
}

pub(crate) fn record(names: &[&str]) -> Result<()> {
    let programs: Vec<Program> = read(Path::new(LIST))?;
    if let Some(unknown) = names.iter().find(|name| programs.iter().all(|program| program.name != **name)) {
        return Err(format!("{LIST} lists no program called {unknown}").into());
    }
    let known: BTreeMap<String, Recorded> = read(Path::new(RECORDED))?;
    let is_wanted = |program: &&Program| {
        names.is_empty() || names.contains(&&*program.name) || !known.contains_key(&program.title())
    };
    let wanted: Vec<_> = programs.iter().filter(is_wanted).collect();
    let (work, recorded) = (WorkFolder::new()?, Mutex::new(known));
    let jobs = wanted.into_iter().map(|program| {
        let job = || {
            let done = program.record(&work)?;
            let ends: Vec<_> = done.runs.iter().map(|run| &*run.ends).collect();
            println!("{}: {}", program.title(), ends.join(", "));
            jobs::lock(&recorded).insert(program.title(), done);
            Ok(())
        };
        Box::new(job) as Job<'_>
    });
    jobs::run(jobs.collect())?;
    let (recorded, mut text) = (jobs::lock(&recorded), Vec::new());
    let in_the_order_of_the_list = programs.iter().filter_map(|program| recorded.get_key_value(&program.title()));
    Serializer::pretty(&mut text).collect_map(in_the_order_of_the_list)?;
    text.push(b'\n');
    files::write(Path::new(RECORDED), &text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_program_is_listed_and_recorded_with_the_compilers_of_codeforces() {
        let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        let programs: Vec<Program> = read(&root.join(LIST)).unwrap();
        let mut names: Vec<_> = programs.iter().map(|program| format!("{}.cpp", program.name)).collect();
        names.sort();
        names.dedup();
        assert_eq!(files::names(&root.join("parity/programs")).unwrap(), names);

        let wanted = programs.iter().map(|program| {
            (program.title(), format!("{}.0", on_codeforces(program.std).version), program.inputs.len())
        });
        let recorded: BTreeMap<String, Recorded> = read(&root.join(RECORDED)).unwrap();
        let recorded = recorded.into_iter().map(|(title, done)| (title, done.gcc, done.runs.len()));
        let mut wanted: Vec<_> = wanted.collect();
        wanted.sort();
        assert_eq!(recorded.collect::<Vec<_>>(), wanted, "cargo site record NAME records what GCC does");
    }

    #[test]
    fn a_run_is_known_by_what_it_prints_and_how_it_ends() {
        let work = WorkFolder::new().unwrap();
        let run = |script: &str| {
            files::write(&work.join("input"), script.as_bytes()).unwrap();
            let Run { ends, stdout } = run(Path::new("sh"), &work.join("input")).unwrap();
            (ends, stdout)
        };
        assert_eq!(run("echo here; echo there >&2; exit 3"), ("exit 3".into(), "here\n".into()));
        assert_eq!(run("echo here; kill -SEGV $$"), ("SIGSEGV".into(), "here\n".into()));
        assert_eq!(run("kill -ABRT $$; echo here"), ("SIGABRT".into(), String::new()));
        assert_eq!(run("kill -KILL $$"), ("never".into(), String::new()));
    }
}
