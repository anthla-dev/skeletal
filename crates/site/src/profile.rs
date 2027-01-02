use std::collections::BTreeMap;
use std::iter::{once, repeat_n};
use std::path::Path;
use std::sync::Mutex;

use common::files::SOURCE;
use serde::{Deserialize, Serialize};
use source::{Code, Standard};
use toolchain::{Order, Program};

use crate::clang::{Clang, give, obey};
use crate::files::{self, Result, WorkFolder};
use crate::jobs::{self, Job};

const PROFILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../profile/clang.json");
const PROGRAMS: [&str; 4] = ["parity/programs", "bench/programs", "cpp/examples", "profile/programs"];
const COMMENTS: &str = "// one\n/* two */\n/// three\n/** four */\n";
const HALF_TYPED: usize = 4;
const MEMORY_LIMIT_MB: f64 = 256.0;
const SHARES: usize = 16;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Profile {
    clang: String,
    unused_then_used: Vec<usize>,
}

impl Profile {
    pub(crate) fn read_text() -> Result<String> {
        files::read_text(Path::new(PROFILE))
    }

    pub(crate) fn parse(text: &str) -> Result<Self> {
        Ok(serde_json::from_str(text)?)
    }

    fn new(clang: &str, used: &[bool]) -> Self {
        let first = (used.first() == Some(&true)).then_some(0);
        let runs = used.chunk_by(PartialEq::eq).map(<[_]>::len);
        Self { clang: clang.into(), unused_then_used: first.into_iter().chain(runs).collect() }
    }

    pub(crate) fn used_by(&self, clang: &str) -> Result<Vec<bool>> {
        if self.clang != clang {
            let problem = format!("profile/clang.json is about Clang {} and not {clang}", self.clang);
            return Err(format!("{problem}; `cargo site profile` records it again").into());
        }
        let runs = self.unused_then_used.iter().zip([false, true].into_iter().cycle());
        Ok(runs.flat_map(|(&count, is_used)| repeat_n(is_used, count)).collect())
    }
}

fn orders(source: &str) -> Vec<Order> {
    let program = |std: Standard, source: &str| {
        let code = Code { std, source: source.into(), files: BTreeMap::new() };
        Program { name: SOURCE.into(), code }
    };
    let whole = Standard::ALL.map(|std| program(std, &format!("{COMMENTS}{source}")));
    let parts = (1..=HALF_TYPED).filter_map(|part| source.get(..source.len() * part / (HALF_TYPED + 1)));
    let checked = whole.into_iter().chain(parts.map(|part| program(Standard::Cpp23, part)));
    let built = Order::Build { program: program(Standard::Cpp23, source), memory_limit_mb: MEMORY_LIMIT_MB };
    checked.map(Order::Check).chain(once(built)).collect()
}

fn add(all: &mut Vec<i32>, marks: &[i32]) {
    all.resize(marks.len(), 0);
    all.iter_mut().zip(marks).for_each(|(all, marks)| *all |= marks);
}

fn used(marks: &[i32], functions: usize) -> Vec<bool> {
    let bits = marks.iter().flat_map(|marks| (0..i32::BITS).map(move |bit| marks >> bit & 1 == 1));
    bits.take(functions).collect()
}

pub(crate) fn record(clang: &Clang, tools: &[(&str, Vec<u8>)]) -> Result<()> {
    let (module, folder) = (files::read(&clang.file())?, WorkFolder::new()?);
    let refused = |problem| format!("Clang can't be marked: {problem:?}");
    let marked = folder.join("clang.wasm");
    files::write(&marked, &rewrite::mark(&module).map_err(refused)?)?;
    let given = give(&folder, tools)?;

    let mut all_orders = Vec::new();
    for folder in PROGRAMS.map(Path::new) {
        for name in files::names(folder)? {
            let orders = orders(&files::read_text(&folder.join(&name))?);
            all_orders.extend(orders.into_iter().map(|order| (name.clone(), order)));
        }
    }
    let (marks, not_built) = (Mutex::new(Vec::new()), Mutex::new(Vec::new()));
    let job = |number: usize| {
        let share = all_orders.iter().skip(number).step_by(SHARES).cloned();
        let (names, orders): (Vec<_>, Vec<_>) = share.unzip();
        let (marked, given, marks, not_built) = (&marked, &given, &marks, &not_built);
        Box::new(move || {
            let done = obey(&WorkFolder::new()?, marked, &orders, given)?;
            add(&mut jobs::lock(marks), &done.marks);
            let failed = names.into_iter().zip(&orders).zip(&done.built);
            let failed = failed.filter(|((_, order), built)| matches!(order, Order::Build { .. }) && !built.ok);
            jobs::lock(not_built).extend(failed.map(|((name, _), _)| name));
            Ok(())
        }) as Job<'_>
    };
    jobs::run((0..SHARES).map(job).collect())?;

    let used = used(&jobs::lock(&marks), rewrite::function_sizes(&module).map_err(refused)?.len());
    let profile = serde_json::to_string(&Profile::new(clang.version(), &used))?;
    files::write(Path::new(PROFILE), (profile + "\n").as_bytes())?;
    println!("{} of the {} functions of Clang are used", used.iter().filter(|used| **used).count(), used.len());
    jobs::lock(&not_built).sort();
    println!("these don't build, with a mistake or something that Clang lacks: {}", jobs::lock(&not_built).join(", "));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_profile_tells_which_functions_are_used_by_the_compiler_it_belongs_to() {
        for used in [vec![], vec![true], vec![false], vec![false, true, true, false, false], vec![true, false, true]] {
            let text = serde_json::to_string(&Profile::new("22.1", &used)).unwrap();
            let profile = Profile::parse(&text).unwrap();
            assert_eq!(profile.used_by("22.1").unwrap(), used, "{text}");
            assert_eq!(
                profile.used_by("23.0").unwrap_err().to_string(),
                "profile/clang.json is about Clang 22.1 and not 23.0; `cargo site profile` records it again"
            );
        }
    }

    #[test]
    fn every_mark_stands_for_one_function_and_those_of_all_runs_add_up() {
        let mut marks = Vec::new();
        add(&mut marks, &[1, i32::MIN]);
        add(&mut marks, &[4, 1]);
        let used: Vec<_> = (0..).zip(used(&marks, 64)).filter_map(|(at, is_used)| is_used.then_some(at)).collect();
        assert_eq!(used, [0, 2, 32, 63]);
        assert_eq!(super::used(&[-1, -1], 33), [true; 33]);
    }

    #[test]
    fn a_program_is_checked_in_every_standard_with_comments_and_while_it_is_typed_and_then_built() {
        let orders = orders("int main() { return 0; } // ü");
        let source = |order: &Order| match order {
            Order::Check(program) | Order::Build { program, .. } => program.code.source.clone(),
            _ => String::new(),
        };
        let sources: Vec<_> = orders.iter().map(source).collect();
        let (commented, others) = sources.split_at(Standard::ALL.len());
        assert!(commented.iter().all(|source| source.strip_prefix(COMMENTS) == others.last().map(String::as_str)));
        assert_eq!(others.iter().map(String::len).collect::<Vec<_>>(), [6, 12, 18, 24, 30]);
        assert!(matches!(orders.last(), Some(Order::Build { .. })));
    }
}
