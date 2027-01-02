use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use conventions::{Import, Language, Piece, Script, Way, pieces, words};

use crate::{assert_none, files, read};

const PAGES: [&str; 4] = ["src/docs.css", "src/docs.js", "src/main.js", "src/styles.css"];
const PACKAGES: [&str; 3] = ["@xterm/addon-fit", "@xterm/xterm", "monaco-editor"];
const PAGE_MODULE: &str = "src/engine/page.js";
const CALLED_BY_RUST: &str = "src/page/browser.js";
const STARTS_WORKERS: &str = "src/page/workers.js";
const COMPILES: &str = "src/workers/builder.test-support.js";
const MAY_KEEP: [(&str, &[&str]); 4] = [
    ("caches", &["src/workers/assets.js", "src/workers/offline.sw.js", "src/workers/retired.sw.js"]),
    ("indexedDB", &["src/page/old-saves.js"]),
    ("localStorage", &["src/page/old-saves.js"]),
    ("sessionStorage", &["src/page/old-saves.js"]),
];

static TEXTS: LazyLock<Vec<(String, String)>> = LazyLock::new(|| {
    let scripts = files().into_iter().filter(|path| path.starts_with("src/") && path.ends_with(".js"));
    scripts.map(|path| (path.clone(), read(&path))).collect()
});

static SCRIPTS: LazyLock<BTreeMap<&str, Script>> =
    LazyLock::new(|| TEXTS.iter().map(|(path, text)| (path.as_str(), Script::read(text))).collect());

static RUST_WITH_SCRIPTS: LazyLock<Vec<(String, String)>> = LazyLock::new(|| {
    let rust = files().into_iter().filter(|path| path.starts_with("crates/") && path.ends_with(".rs"));
    rust.map(|path| (path.clone(), read(&path))).filter(|(_, text)| text.contains("#[wasm_bindgen")).collect()
});

fn is_test(path: &str) -> bool {
    path.ends_with(".test.js") || path.ends_with(".test-support.js")
}

fn on_the_site() -> impl Iterator<Item = (&'static str, &'static Script<'static>)> {
    SCRIPTS.iter().map(|(path, script)| (*path, script)).filter(|(path, _)| !is_test(path))
}

fn layer(path: &str) -> &str {
    path.strip_prefix("src/").and_then(|path| path.split_once('/')).map_or("", |(folder, _)| folder)
}

fn target(path: &str, import: &Import) -> Option<String> {
    let mut steps: Vec<_> = path.rsplit_once('/')?.0.split('/').collect();
    for step in import.from.starts_with('.').then(|| import.from.split('?').next())??.split('/') {
        match step {
            "." => {}
            ".." => drop(steps.pop()),
            step => steps.push(step),
        }
    }
    Some(steps.join("/"))
}

fn targets(path: &str, script: &Script) -> Vec<(String, Way)> {
    script.imports.iter().filter_map(|import| Some((target(path, import)?, import.way))).collect()
}

fn offered_by_rust(text: &str) -> Vec<String> {
    let marked = text.split("#[wasm_bindgen").skip(1).filter_map(|rest| rest.split_once(']'));
    let offered = marked.filter(|(_, item)| item.trim_start().starts_with("pub "));
    let name = |(mark, item): (&str, &str)| {
        let named = mark.split_once("js_name = ").map(|(_, name)| name);
        words(named.or_else(|| Some(item.split_once("fn ")?.1))?).next().map(str::to_owned)
    };
    offered.filter_map(name).collect()
}

#[test]
fn src_holds_its_folders_and_what_starts_the_two_pages() {
    let files = files().into_iter().filter(|path| path.starts_with("src/"));
    let is_loose = |path: &String| !matches!(layer(path), "page" | "shared" | "workers") && !PAGES.contains(&&**path);
    let loose: Vec<_> = files.filter(is_loose).collect();
    assert_none(&loose, "Put each script in page/, shared/ or workers/. What is in engine/ is made from crates/:");
}

#[test]
fn a_script_imports_only_from_its_own_folder_and_from_those_below() {
    let mut found = Vec::new();
    for (path, script) in on_the_site() {
        let below: &[&str] = match layer(path) {
            "shared" => &["engine", "shared"],
            "workers" => &["engine", "shared", "workers"],
            "page" => &["engine", "shared", "page"],
            _ => &["engine", "page", ""],
        };
        for (target, way) in targets(path, script) {
            if way != Way::ByAddress && !below.contains(&layer(&target)) {
                found.push(format!("{path} imports {target}"));
            }
        }
    }
    assert_none(&found, "engine ← shared ← workers, and shared ← page. Move what both sides need into shared/:");
}

#[test]
fn rust_calls_only_one_of_our_scripts() {
    let mut called = BTreeSet::new();
    for (_, text) in RUST_WITH_SCRIPTS.iter() {
        let pieces = pieces(Language::Rust, text);
        for (before, after) in pieces.iter().zip(pieces.iter().skip(1)) {
            if let (Piece::Code(code), Piece::Quoted(script)) = (before, after)
                && ["(raw_module = ", "(module = ", "(inline_js = "].iter().any(|start| code.ends_with(start))
            {
                called.insert(*script);
            }
        }
    }
    assert_eq!(called, BTreeSet::from(["\"../page/browser.js\""]), "Use web-sys, or offer it in {CALLED_BY_RUST}");
}

#[test]
fn what_only_tests_call_is_not_on_the_site() {
    let found: Vec<_> = on_the_site()
        .flat_map(|(path, script)| targets(path, script).into_iter().map(move |(target, _)| (path, target)))
        .filter(|(_, target)| target.starts_with("src/engine/probe.") || is_test(target))
        .map(|(path, target)| format!("{path} imports {target}"))
        .collect();
    assert_none(&found, "The page has everything in its own module:");
}

#[test]
fn only_the_page_uses_packages_and_only_those_it_wraps_for_rust() {
    let mut found = Vec::new();
    for (path, script) in on_the_site() {
        for from in script.imports.iter().map(|import| import.from).filter(|from| !from.starts_with('.')) {
            let is_wrapped =
                PACKAGES.iter().any(|package| from.strip_prefix(package).is_some_and(|rest| !rest.starts_with('-')));
            if layer(path) != "page" || !is_wrapped {
                found.push(format!("{path} imports {from}"));
            }
        }
    }
    assert_none(&found, "Nothing else is on the site. Is there a crate for it?");
}

#[test]
fn workers_start_in_one_place() {
    let mut found = Vec::new();
    for (path, script) in SCRIPTS.iter().filter(|(path, _)| **path != STARTS_WORKERS) {
        if script.words.contains(&"Worker") && !is_test(path) {
            found.push(format!("{path} names Worker"));
        }
        let workers = targets(path, script).into_iter().filter(|(target, _)| target.ends_with(".worker.js"));
        found.extend(workers.map(|(target, _)| format!("{path} loads {target}")));
    }
    assert_none(
        &found,
        "Start it in src/page/workers.js, with new Worker(new URL(…, import.meta.url)), so that Vite finds it:",
    );
}

#[test]
fn the_browser_keeps_files_of_the_site_and_nothing_of_the_visitor() {
    let mut found = Vec::new();
    for (path, script) in on_the_site() {
        let kept = MAY_KEEP.iter().filter(|(store, places)| script.words.contains(store) && !places.contains(&path));
        found.extend(kept.map(|(store, _)| format!("{path} uses {store}")));
    }
    assert_none(&found, "Skeletal saves nothing in the browser, and says so on its page:");
}

#[test]
fn names_are_in_camel_case() {
    let is_snake_case = |word: &str| {
        let is_part =
            |part: &str| !part.is_empty() && part.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
        let is_number = word.starts_with(|c: char| c.is_ascii_digit());
        !is_number && word.contains('_') && word.split('_').all(is_part)
    };
    let mut found = BTreeSet::new();
    for (path, script) in on_the_site() {
        found.extend(script.words.iter().filter(|word| is_snake_case(word)).map(|word| format!("{path} names {word}")));
    }
    let found: Vec<_> = found.into_iter().collect();
    assert_none(&found, "Only Rust and C++ use snake_case. Put a name that a library insists on in quotes:");
}

#[test]
fn everything_that_is_offered_is_used() {
    let mut used: BTreeSet<(String, &str)> = BTreeSet::new();
    for (path, script) in SCRIPTS.iter() {
        let imports = script.imports.iter().filter_map(|import| Some((target(path, import)?, &import.names)));
        used.extend(imports.flat_map(|(target, names)| names.iter().map(move |name| (target.clone(), *name))));
    }
    for (_, text) in RUST_WITH_SCRIPTS.iter().filter(|(path, _)| path.starts_with("crates/browser/")) {
        used.extend(words(text).map(|word| (CALLED_BY_RUST.into(), word)));
    }
    let by_scripts =
        on_the_site().flat_map(|(path, script)| script.exports.iter().map(move |name| (path, (*name).to_owned())));
    let by_rust = RUST_WITH_SCRIPTS.iter().filter(|(path, _)| path.starts_with("crates/page/"));
    let by_rust = by_rust.flat_map(|(_, text)| offered_by_rust(text)).map(|name| (PAGE_MODULE, name));
    let offered: Vec<_> = by_scripts.chain(by_rust).collect();
    assert!(
        offered.contains(&(PAGE_MODULE, "startAgain".into())) && offered.contains(&(CALLED_BY_RUST, "keepWork".into()))
    );
    let is_used = |path: &str, name: &str| used.contains(&(path.into(), name)) || used.contains(&(path.into(), "*"));
    let found: Vec<_> = offered
        .iter()
        .filter(|(path, name)| !is_used(path, name))
        .map(|(path, name)| format!("{path} exports {name}, which nothing imports"))
        .collect();
    assert_none(&found, "Remove the export, or the code, instead of keeping it for later:");
}

#[test]
fn a_test_that_compiles_programs_says_so_in_its_name() {
    let tests = SCRIPTS.iter().filter(|(path, _)| path.ends_with(".test.js") && !path.ends_with(".compile.test.js"));
    let found: Vec<_> = tests
        .filter(|(path, script)| targets(path, script).iter().any(|(target, _)| target == COMPILES))
        .map(|(path, _)| format!("{path} imports {COMPILES}"))
        .collect();
    assert_none(&found, "npm test has to stay quick. Call it *.compile.test.js, and npm run test:compile runs it:");
}

#[test]
fn no_script_imports_itself_through_others() {
    fn visit<'a>(path: &'a str, trail: &mut Vec<&'a str>, done: &mut BTreeSet<&'a str>, found: &mut Vec<String>) {
        if let Some(start) = trail.iter().position(|known| *known == path) {
            found.push([&trail[start..], &[path]].concat().join(" → "));
            return;
        }
        let Some((path, script)) = SCRIPTS.get_key_value(path).filter(|(path, _)| !done.contains(**path)) else {
            return;
        };
        trail.push(path);
        for (target, _) in targets(path, script).into_iter().filter(|(_, way)| *way != Way::ByAddress) {
            if let Some((target, _)) = SCRIPTS.get_key_value(&*target) {
                visit(target, trail, done, found);
            }
        }
        trail.pop();
        done.insert(path);
    }
    let (mut done, mut found) = (BTreeSet::new(), Vec::new());
    for path in SCRIPTS.keys() {
        visit(path, &mut Vec::new(), &mut done, &mut found);
    }
    assert_none(&found, "Move what both need into a script of its own:");
}
