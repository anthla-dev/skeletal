use std::iter;

use common::text::escape;
use source::{Lexer, Token};

fn color(token: Token, is_called: bool) -> Option<&'static str> {
    Some(match token {
        Token::Directive(_) => "directive",
        Token::Header { .. } | Token::Text | Token::Letter => "string",
        Token::Number => "number",
        Token::Word("if" | "else" | "for" | "while" | "return" | "break" | "using") => "control",
        Token::Word("namespace" | "int" | "long" | "void" | "char" | "bool" | "auto" | "const") => "keyword",
        Token::Word("std" | "string" | "vector" | "map" | "set" | "mt19937" | "ifstream") => "type",
        Token::Word(_) if is_called => "call",
        Token::Word(_) => "name",
        Token::EndOfDirective | Token::Scope | Token::Arrow | Token::Mark(_) => return None,
    })
}

fn colored(code: &str) -> String {
    let part = |range| escape(code.get(range).unwrap_or_default());
    let mut lexer = Lexer::new(code);
    let mut done = 0;
    let parts = iter::from_fn(|| {
        let token = lexer.next()?;
        let span = lexer.span();
        let between = part(done..span.start);
        done = span.end;
        let is_called = code.get(done..).is_some_and(|rest| rest.starts_with('('));
        let text = part(span);
        Some(match color(token, is_called) {
            Some(color) => format!(r#"{between}<span class="cpp-{color}">{text}</span>"#),
            None => between + &text,
        })
    });
    let colored: String = parts.collect();
    colored + &part(done..code.len())
}

fn figure(name: &str, code: &str) -> String {
    let copy = r#"<button type="button" class="docs-copy">Copy</button>"#;
    format!("<figure class=\"docs-code\"><figcaption>{name}{copy}</figcaption>{code}</figure>\n")
}

pub(crate) fn cpp(name: &str, code: &str) -> String {
    figure(name, &format!(r#"<pre tabindex="0"><code>{}</code></pre>"#, colored(code)))
}

pub(crate) fn command(command: &str) -> String {
    let word = |word| format!(r#"<span class="word">{}</span>"#, escape(word));
    let words: Vec<_> = command.split_whitespace().map(word).collect();
    figure("Terminal", &format!(r#"<pre class="wrap"><code>{}</code></pre>"#, words.join(" ")))
}

pub(crate) fn session(text: &str) -> String {
    let typed = text.trim_end();
    format!("<pre class=\"docs-session\"><b>$</b>{}</pre>\n", escape(typed.strip_prefix('$').unwrap_or(typed)))
}

fn key(key: &str) -> String {
    match key.split_once('/') {
        Some(("", "")) | None => format!("<kbd>{}</kbd>", escape(key)),
        Some(("", on_a_mac)) => format!(r#"<kbd data-mac="{on_a_mac}" hidden></kbd>"#),
        Some((key, on_a_mac)) => format!(r#"<kbd data-mac="{on_a_mac}">{key}</kbd>"#),
    }
}

pub(crate) fn keys(keys: &str) -> String {
    format!(r#"<span class="docs-keys">{}</span>"#, keys.split(" + ").map(key).collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_is_colored_as_in_the_editor() {
        let html = colored("#include <map>\nint main() { std::cout << \"a<b\" << 1; } // end");
        let spans = html.replace("<span class=\"cpp-", "[").replace("\">", " ").replace("</span>", "]");
        assert_eq!(
            spans,
            "[directive #include] [string &lt;map&gt;]\n[keyword int] [call main]() { [type std]::[name cout] \
             &lt;&lt; [string &quot;a&lt;b&quot;] &lt;&lt; [number 1]; } // end"
        );
    }

    #[test]
    fn a_command_can_break_only_between_its_words() {
        assert!(command("g++ -O2 \n main.cpp").contains(
            r#"<span class="word">g++</span> <span class="word">-O2</span> <span class="word">main.cpp</span>"#
        ));
    }

    #[test]
    fn a_key_can_have_another_name_on_a_mac_or_only_exist_there() {
        assert_eq!(
            keys("Ctrl/⌘ + /Shift + /"),
            r#"<span class="docs-keys"><kbd data-mac="⌘">Ctrl</kbd><kbd data-mac="Shift" hidden></kbd><kbd>/</kbd></span>"#
        );
    }
}
