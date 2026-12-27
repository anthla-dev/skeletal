#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::Serialize;
use serde_json::json;
use ts_rs::{Config, TS};

struct Contract {
    config: Config,
    lines: Vec<String>,
}

impl Contract {
    fn new() -> Self {
        Self { config: Config::new().with_large_int("number"), lines: Vec::new() }
    }

    fn constant(&mut self, name: &str, value: &impl Serialize) {
        let value = serde_json::to_string_pretty(value).unwrap_or_default();
        let kind = if value.starts_with(['{', '[']) { " as const" } else { "" };
        self.lines.push(format!("export const {name} = {value}{kind};"));
    }

    fn shared<T: TS>(&mut self) {
        self.lines.push(format!("export {}", T::decl(&self.config)));
    }

    fn part<T: TS>(&mut self) {
        self.lines.push(T::decl(&self.config));
    }
}

pub fn typescript() -> String {
    let mut contract = Contract::new();

    contract.constant("LIMITS", &common::limits::LIMITS);
    contract.constant("REPOSITORY", &common::REPOSITORY);
    contract.constant("SOURCE", &common::files::SOURCE);
    contract.constant("CHECKER", &common::files::CHECKER);
    contract.constant("INTERACTOR", &common::files::INTERACTOR);
    contract.constant("FIRST_INPUT", &common::files::FIRST_INPUT);
    contract.constant("TOOLS_CACHE", &common::files::TOOLS_CACHE);
    let examples = [
        (common::files::CHECKER, common::files::CHECKER_EXAMPLE),
        (common::files::INTERACTOR, common::files::INTERACTOR_EXAMPLE),
    ];
    contract.constant("EXAMPLES", &BTreeMap::from(examples));

    let on_codeforces: BTreeMap<_, _> =
        explorer::Standard::ALL.map(|standard| (standard.name(), standard.on_codeforces())).into();
    contract.constant("EXPLORER_HOST", &explorer::HOST);
    contract.constant("CODEFORCES_GCC", &on_codeforces);

    let checkers = judge::Checker::ALL.map(|checker| json!({ "id": checker, "label": checker.label() }));
    contract.constant("CHECKERS", &checkers);
    contract.constant("VERDICT_LABELS", &BTreeMap::from(judge::Verdict::ALL.map(|verdict| (verdict, verdict.label()))));
    contract.constant("DEFAULT_SETTINGS", &judge::DEFAULT_SETTINGS);
    contract.constant("DEFAULT_COMPILE_COMMAND", &terminal::DEFAULT_COMMAND);

    contract.constant("IMPORT_HASH", &statement::LINK_START);

    contract.constant("OVERFLOW_FLAG", &rewrite::OVERFLOW_FLAG);
    contract.constant("UNMAPPED", &rewrite::UNMAPPED);
    contract.constant("SAMPLER", &rewrite::SAMPLER);
    contract.constant("FUEL", &rewrite::FUEL);
    contract.constant("HOPS", &rewrite::HOPS);
    contract.constant("ENTER", &rewrite::ENTER);
    contract.constant("MOST_STACKS", &rewrite::MOST_STACKS);
    contract.constant("STACK_BYTES", &rewrite::STACK_BYTES);

    contract.constant("PIPE_BYTES", &pipe::PIPE_BYTES);
    contract.constant("TRANSCRIPT_BYTES", &pipe::TRANSCRIPT_BYTES);
    contract.constant("TURN_BYTES", &pipe::TURN_BYTES);

    contract.shared::<explorer::Standard>();
    contract.shared::<explorer::Code>();

    contract.shared::<judge::Checker>();
    contract.shared::<judge::Settings>();
    contract.part::<judge::Comparison>();
    contract.part::<judge::DiffRow>();
    contract.shared::<judge::DiffWindow>();
    contract.shared::<judge::Verdict>();
    contract.part::<judge::TrapKind>();
    contract.part::<judge::Trap>();
    contract.shared::<judge::Rules>();
    contract.shared::<judge::Ran>();
    contract.shared::<judge::Outcome>();
    contract.shared::<judge::Case>();
    contract.shared::<judge::Opinion>();

    contract.shared::<locate::Place>();
    contract.shared::<locate::Moment>();
    contract.shared::<locate::Span>();

    contract.shared::<pipe::Side>();
    contract.shared::<pipe::Turn>();
    contract.shared::<pipe::Transcript>();

    contract.shared::<sandbox::Job>();
    contract.shared::<sandbox::Thrown>();
    contract.shared::<sandbox::Ending>();
    contract.shared::<sandbox::Printed>();

    contract.shared::<source::Facts>();
    contract.part::<source::ScopeKind>();
    contract.shared::<source::Scope>();
    contract.part::<source::Severity>();
    contract.shared::<source::Message>();
    contract.shared::<source::Log>();

    contract.part::<statement::Sample>();
    contract.shared::<statement::Statement>();

    contract.lines.join("\n\n") + "\n"
}

pub fn path() -> PathBuf {
    [env!("CARGO_MANIFEST_DIR"), "..", "..", "src", "engine", "contract.ts"].iter().collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_file_that_typescript_reads_is_up_to_date() {
        let written = std::fs::read_to_string(super::path()).unwrap_or_default();
        assert!(written == super::typescript(), "Run `cargo run -p contract` and commit src/engine/contract.ts.");
    }
}
