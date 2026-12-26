use serde::Serialize;

use crate::lexer::{Lexer, Token};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "lowercase")]
pub enum ScopeKind {
    Function,
    Type,
    Namespace,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct Scope {
    pub kind: ScopeKind,
    pub name: String,
}

const OPEN: Token = Token::Mark(b'(');
const CLOSE: Token = Token::Mark(b')');

fn after_template(header: &[Token]) -> usize {
    if header.first() != Some(&Token::Word("template")) {
        return 0;
    }
    let mut depth = 0_u32;
    for (at, token) in header.iter().enumerate() {
        match token {
            Token::Mark(b'<') => depth += 1,
            Token::Mark(b'>') if depth <= 1 => return at + 1,
            Token::Mark(b'>') => depth -= 1,
            _ => {}
        }
    }
    0
}

fn qualified_name(header: &[Token]) -> Option<(String, usize)> {
    let mut name = String::new();
    let mut at = 0;
    loop {
        if header.get(at) == Some(&Token::Mark(b'~')) {
            name.push('~');
            at += 1;
        }
        let Some(Token::Word(word)) = header.get(at) else { return None };
        name.push_str(word);
        at += 1;
        if *word == "operator" {
            let (symbol, length) = operator(header.get(at..).unwrap_or_default());
            return Some((name + &symbol, at + length));
        }
        if header.get(at) != Some(&Token::Scope) {
            return Some((name, at));
        }
        name.push_str("::");
        at += 1;
    }
}

fn operator(header: &[Token]) -> (String, usize) {
    if header.starts_with(&[OPEN, CLOSE, OPEN]) {
        return (String::new(), 2);
    }
    let length = header.iter().position(|token| *token == OPEN).unwrap_or(header.len());
    let symbol = header.iter().take(length).fold(String::new(), |text, token| match token {
        Token::Word(word) => text + " " + word,
        Token::Mark(mark) => text + &char::from(*mark).to_string(),
        Token::Arrow => text + "->",
        Token::Scope => text + "::",
        Token::Text => text + "\"\"",
        _ => text,
    });
    (symbol, length)
}

fn named(header: &[Token]) -> Option<Scope> {
    let after_parentheses = header.iter().rposition(|token| matches!(*token, OPEN | CLOSE)).map_or(0, |at| at + 1);
    let tail = header.get(after_parentheses.max(after_template(header))..)?;
    tail.iter().enumerate().rev().find_map(|(at, token)| {
        let kind = match token {
            Token::Word("struct" | "class" | "union" | "enum") => ScopeKind::Type,
            Token::Word("namespace") => ScopeKind::Namespace,
            _ => return None,
        };
        let (name, _) = qualified_name(tail.get(at + 1..)?)?;
        (!matches!(name.as_str(), "class" | "struct")).then_some(Scope { kind, name })
    })
}

fn matching_parentheses(header: &[Token]) -> Vec<Option<usize>> {
    let mut closing = vec![None; header.len()];
    let mut open = Vec::new();
    for (at, token) in header.iter().enumerate() {
        match *token {
            OPEN => open.push(at),
            CLOSE => {
                if let Some(slot) = open.pop().and_then(|start| closing.get_mut(start)) {
                    *slot = Some(at);
                }
            }
            _ => {}
        }
    }
    closing
}

fn ends_a_signature(header: &[Token], closing: &[Option<usize>], mut at: usize) -> bool {
    loop {
        at += match header.get(at) {
            None | Some(Token::Arrow | Token::Mark(b':') | Token::Word("requires")) => return true,
            Some(Token::Word("const" | "volatile" | "override" | "final" | "mutable" | "try") | Token::Mark(b'&')) => 1,
            Some(Token::Word("noexcept" | "throw" | "__attribute__")) => {
                closing.get(at + 1).copied().flatten().map_or(1, |end| end + 1 - at)
            }
            Some(_) => return false,
        };
    }
}

fn function(header: &[Token]) -> Option<Scope> {
    let closing = matching_parentheses(header);
    let mut at = after_template(header);
    while let Some(token) = header.get(at) {
        let name = match token {
            Token::Word("if" | "for" | "while" | "switch" | "catch" | "return" | "case" | "do" | "else") => {
                return None;
            }
            Token::Word(_) | Token::Mark(b'~') => qualified_name(header.get(at..)?),
            _ => None,
        };
        let Some((name, length)) = name else {
            at += 1;
            continue;
        };
        at += length;
        let Some(end) = closing.get(at).copied().flatten() else { continue };
        let introduces = matches!(
            name.as_str(),
            "decltype"
                | "alignas"
                | "noexcept"
                | "requires"
                | "explicit"
                | "__attribute__"
                | "__declspec"
                | "sizeof"
                | "alignof"
        );
        if introduces {
            at = end + 1;
        } else if ends_a_signature(header, &closing, end + 1) {
            return Some(Scope { kind: ScopeKind::Function, name: format!("{name}()") });
        }
    }
    None
}

pub fn enclosing(before_the_cursor: &str) -> Vec<Scope> {
    let mut open: Vec<Option<Scope>> = Vec::new();
    let mut header = Vec::new();
    let mut in_directive = false;
    for token in Lexer::new(before_the_cursor) {
        match token {
            Token::Directive(_) => {
                in_directive = true;
                header.clear();
            }
            Token::EndOfDirective => in_directive = false,
            _ if in_directive => {}
            Token::Mark(b'{') => {
                open.push(named(&header).or_else(|| function(&header)));
                header.clear();
            }
            Token::Mark(b'}') => {
                open.pop();
                header.clear();
            }
            Token::Mark(b';') => header.clear(),
            token => header.push(token),
        }
    }
    open.into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn at(source: &str) -> Vec<String> {
        enclosing(source.split('|').next().unwrap()).into_iter().map(|scope| scope.name).collect()
    }

    #[test]
    fn the_function_around_the_cursor_is_found() {
        assert_eq!(at("#include <bits/stdc++.h>\nint main() {\n    int w;\n    |\n}\n"), ["main()"]);
        assert_eq!(at("int main() {\n}\n|"), Vec::<String>::new());
    }

    #[test]
    fn loops_ifs_and_lambdas_are_left_out() {
        let source = "void solve() {\n  for (int i = 0; i < n; i++) {\n    if (a[i] > 0) {\n      auto f = [&](int x) {\n |  };\n    }\n  }\n}";
        assert_eq!(at(source), ["solve()"]);
        assert_eq!(at("int main() { sort(a.begin(), a.end(), [&](int x, int y) { |"), ["main()"]);
        assert_eq!(at("int main() { do { while (f(x)) { } else if (g(y)) { |"), ["main()"]);
        assert_eq!(at("int main() { vector<int> a = { |"), ["main()"]);
        assert_eq!(at("int main() { switch (f(x)) { case f(1): { |"), ["main()"]);
    }

    #[test]
    fn types_namespaces_and_methods_nest() {
        let source =
            "namespace lib {\ntemplate <class T> struct Seg {\n  T query(int l, int r) const {\n    |\n  }\n};\n}";
        assert_eq!(at(source), ["lib", "Seg", "query()"]);
        assert_eq!(at("namespace a::b { enum class Color : int { |"), ["a::b", "Color"]);
        assert_eq!(at("struct A : public B { |"), ["A"]);
        assert_eq!(at("namespace { union { |"), Vec::<String>::new());
    }

    #[test]
    fn braces_in_strings_characters_comments_and_macros_do_not_count() {
        let source = "#define LOOP {\\\n{\nint main() {\n  // }\n  /* } */\n  string s = \"}\";\n  char c = '}';\n  auto r = R\"(})\"; |\n}";
        assert_eq!(at(source), ["main()"]);
        assert_eq!(at("int main() { printf(\"{ |"), ["main()"]);
    }

    #[test]
    fn operators_constructors_and_long_signatures_have_their_names() {
        for (source, name) in [
            ("bool operator<(const P& a, const P& b) {|", "operator<()"),
            ("int operator()(int x) const {|", "operator()"),
            ("explicit operator bool() const {|", "operator bool()"),
            ("T& operator[](int i) {|", "operator[]()"),
            ("void Graph::dfs(int u) {|", "Graph::dfs()"),
            ("Graph::~Graph() {|", "Graph::~Graph()"),
            ("Seg(int n) : n(n), t(4 * n) {|", "Seg()"),
            ("auto f(int a) -> function<void(int)> {|", "f()"),
            ("decltype(auto) g() noexcept(true) {|", "g()"),
            ("void f() throw() {|", "f()"),
            ("__attribute__((noinline)) void relax(int n) {|", "relax()"),
            ("[[nodiscard]] int h() {|", "h()"),
            ("template <class T> requires C<T> void k(T x) requires D<T> {|", "k()"),
        ] {
            assert_eq!(at(source), [name], "{source}");
        }
        assert_eq!(at(&format!("void f({}int z) {{|", "const std::vector<int>& a, ".repeat(100))), ["f()"]);
    }

    #[test]
    fn hostile_code_takes_no_longer_than_its_length() {
        let started = std::time::Instant::now();
        for source in [
            format!("void f() {{\n{}", "g(".repeat(100_000)),
            format!("int {}) {{", "a,".repeat(100_000)),
            format!("{}{} {{", "(".repeat(50_000), ")".repeat(50_000)),
            format!("x{}() {{", " :: x".repeat(50_000)),
            "{".repeat(200_000),
            format!("{})x {{", "a(".repeat(50_000)),
            format!("{}( {{", "struct a ".repeat(50_000)),
            format!("{} {{", "a() ".repeat(50_000)),
            format!("{} {{", "template <".repeat(50_000)),
            format!("{}{} {{", "a() noexcept(".repeat(50_000), ")".repeat(50_000)),
        ] {
            enclosing(&source);
        }
        assert!(started.elapsed().as_secs() < 5, "{:?}", started.elapsed());
    }

    proptest! {
        #[test]
        fn any_code_has_scopes(source in r#"([a-z(){};:<>~=&"'#\n ]|struct|template|operator|namespace|->|::){0,60}"#) {
            enclosing(&source);
        }
    }
}
