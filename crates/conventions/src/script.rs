use crate::{Language, Piece, pieces, words};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    AtOnce,
    Later,
    ByAddress,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Import<'a> {
    pub from: &'a str,
    pub names: Vec<&'a str>,
    pub way: Way,
}

#[derive(Debug, Default)]
pub struct Script<'a> {
    pub imports: Vec<Import<'a>>,
    pub exports: Vec<&'a str>,
    pub words: Vec<&'a str>,
}

const ALL: &str = "*";
const BEFORE_A_NAME: [&str; 5] = ["async", "class", "const", "function", "let"];

fn first_word(part: &str) -> Option<&str> {
    part.split_whitespace().next()
}

fn imported(clause: &str) -> Vec<&str> {
    let (whole, named) = clause.split_once('{').unwrap_or((clause, ""));
    let whole = whole.split(',').filter_map(first_word).map(|name| if name == ALL { ALL } else { "default" });
    whole.chain(named.split([',', '}']).filter_map(first_word)).collect()
}

fn exported(rest: &str) -> Vec<&str> {
    if rest.starts_with(ALL) {
        return Vec::new();
    }
    match rest.strip_prefix('{').and_then(|list| list.split('}').next()) {
        Some(names) => names.split(',').filter_map(|name| name.split_whitespace().next_back()).collect(),
        None => words(rest).find(|word| !BEFORE_A_NAME.contains(word)).into_iter().collect(),
    }
}

fn import<'a>(before: &'a str, quoted: &'a str) -> Option<Import<'a>> {
    let (before, from) = (before.trim_end(), quoted.strip_prefix(['\'', '"'])?.strip_suffix(['\'', '"'])?);
    let (names, way) = if let Some(statement) = before.strip_suffix(" from") {
        let (_, clause) = [statement.rsplit_once("import "), statement.rsplit_once("export ")]
            .into_iter()
            .flatten()
            .min_by_key(|(_, clause)| clause.len())?;
        (imported(clause), Way::AtOnce)
    } else if before.ends_with("import") {
        (Vec::new(), Way::AtOnce)
    } else if before.ends_with("import(") {
        (vec![ALL], Way::Later)
    } else if before.ends_with("new URL(") && from.starts_with('.') {
        (vec![ALL], Way::ByAddress)
    } else {
        return None;
    };
    Some(Import { from, names, way })
}

impl<'a> Script<'a> {
    pub fn read(text: &'a str) -> Self {
        let (mut script, mut before) = (Self::default(), "");
        for piece in pieces(Language::Script, text) {
            match piece {
                Piece::Code(code) => {
                    script.words.extend(words(code));
                    script.exports.extend(code.split("export ").skip(1).flat_map(exported));
                    before = code;
                }
                Piece::Quoted(quoted) => {
                    script.imports.extend(import(before, quoted));
                    before = "";
                }
                Piece::Comment(_) => {}
            }
        }
        script
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn import(from: &'static str, names: &[&'static str], way: Way) -> Import<'static> {
        Import { from, names: names.to_vec(), way }
    }

    #[test]
    fn every_way_to_load_something_is_found() {
        let script = Script::read(
            "import { a, b as c } from './a.js';
            import D, { e } from 'd/e.js';
            import * as f from './f.js';
            import './g.css';
            import {
              h,
              i,
            } from \"./h.js\";
            export { j as k } from './j.js';
            const l = () => import('./l.js'), m = import(l), n = import(`${m}?again`);
            const o = new Worker(new URL('../o.js', import.meta.url)), p = new URL('https://a.b'), q = Array.from('q');",
        );
        assert_eq!(
            script.imports,
            [
                import("./a.js", &["a", "b"], Way::AtOnce),
                import("d/e.js", &["default", "e"], Way::AtOnce),
                import("./f.js", &["*"], Way::AtOnce),
                import("./g.css", &[], Way::AtOnce),
                import("./h.js", &["h", "i"], Way::AtOnce),
                import("./j.js", &["j"], Way::AtOnce),
                import("./l.js", &["*"], Way::Later),
                import("../o.js", &["*"], Way::ByAddress),
            ]
        );
        assert_eq!(script.exports, ["k"]);
    }

    #[test]
    fn what_a_script_offers_is_known_by_its_name() {
        let script = Script::read(
            "export const a = 1, hidden = 2;
            export async function b() {}
            export function c() {}
            export class D {}
            export { e, f as g };
            export * from './h.js';
            export default a;",
        );
        assert_eq!(script.exports, ["a", "b", "c", "D", "e", "g", "default"]);
    }

    #[test]
    fn a_word_in_quotes_is_no_word_of_the_code() {
        assert_eq!(Script::read("a.b_c('d', `e ${$f} g`, /h/)").words, ["a", "b_c", "$f"]);
    }
}
