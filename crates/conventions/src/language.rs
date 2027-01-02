#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Script,
    Cpp,
    Rust,
    Json,
    Css,
    Settings,
    Markup,
    Unread,
}

const WORDS_BEFORE_A_PATTERN: [&str; 7] = ["await", "case", "else", "in", "of", "return", "typeof"];

pub(crate) fn is_in_a_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

fn last_word(before: &str) -> &str {
    before.rsplit(|c| !is_in_a_word(c)).next().unwrap_or_default()
}

fn to_the_end_of(rest: &str, end: &str) -> usize {
    rest.find(end).map_or(rest.len(), |at| at + end.len())
}

fn in_quotes(rest: &str, may_go_on: bool, may_escape: bool) -> Option<usize> {
    let mut letters = rest.char_indices();
    let (_, quote) = letters.next()?;
    while let Some((at, letter)) = letters.next() {
        match letter {
            '\\' if may_escape => drop(letters.next()),
            '\n' if !may_go_on => return None,
            _ if letter == quote => return Some(at + quote.len_utf8()),
            _ => {}
        }
    }
    None
}

fn raw(before: &str, rest: &str) -> Option<usize> {
    let marked = rest.strip_prefix('r')?;
    let text =
        marked.trim_start_matches('#').strip_prefix('"').filter(|_| matches!(last_word(before), "" | "b" | "c"))?;
    let hashes = "#".repeat(marked.len() - text.len() - 1);
    Some(rest.len() - text.len() + to_the_end_of(text, &format!("\"{hashes}")))
}

fn letter(rest: &str) -> Option<usize> {
    let mut letters = rest.char_indices().skip(1);
    match letters.next()? {
        (_, '\\') => Some(3 + to_the_end_of(rest.get(3..)?, "'")),
        _ => letters.next().filter(|&(_, c)| c == '\'').map(|(at, _)| at + 1),
    }
}

fn pattern(before: &str, rest: &str) -> Option<usize> {
    let before = before.trim_end();
    let follows_a_value = before.ends_with(|c| is_in_a_word(c) || matches!(c, ')' | ']' | '}' | '\'' | '"' | '`'));
    if follows_a_value && !WORDS_BEFORE_A_PATTERN.contains(&last_word(before)) {
        return None;
    }
    let (mut letters, mut is_in_a_set) = (rest.char_indices().skip(1), false);
    while let Some((at, letter)) = letters.next() {
        match letter {
            '\\' => drop(letters.next()),
            '\n' => return None,
            '[' | ']' => is_in_a_set = letter == '[',
            '/' if !is_in_a_set => return Some(at + 1),
            _ => {}
        }
    }
    None
}

impl Language {
    pub fn of(path: &str) -> Option<Self> {
        Some(match path.rsplit(['/', '.']).next()? {
            "js" | "mjs" | "ts" => Self::Script,
            "cpp" | "h" | "functional" | "type_traits" => Self::Cpp,
            "rs" => Self::Rust,
            "json" => Self::Json,
            "css" => Self::Css,
            "_headers" | "gitignore" | "npmrc" | "toml" | "yml" => Self::Settings,
            "html" | "md" => Self::Markup,
            "LICENSE" | "lock" | "png" => Self::Unread,
            _ => return None,
        })
    }

    pub(crate) fn comment(self, before: &str, rest: &str) -> Option<usize> {
        let (to_the_line_end, to_an_end) = match self {
            Self::Script | Self::Cpp | Self::Rust | Self::Json => (Some("//"), Some(("/*", "*/"))),
            Self::Css => (None, Some(("/*", "*/"))),
            Self::Settings => ((before.is_empty() || before.ends_with(char::is_whitespace)).then_some("#"), None),
            Self::Markup => (None, Some(("<!--", "-->"))),
            Self::Unread => (None, None),
        };
        if to_the_line_end.is_some_and(|start| rest.starts_with(start)) {
            return Some(rest.find('\n').unwrap_or(rest.len()));
        }
        to_an_end.filter(|(start, _)| rest.starts_with(start)).map(|(_, end)| to_the_end_of(rest, end))
    }

    pub(crate) fn quoted(self, before: &str, rest: &str) -> Option<usize> {
        let is_in_a_number = || last_word(before).starts_with(|c: char| c.is_ascii_digit());
        match (self, rest.chars().next()?) {
            (Self::Markup | Self::Unread, _) => None,
            (Self::Rust, 'r') => raw(before, rest),
            (Self::Rust, '\'') => letter(rest),
            (Self::Rust, '"') => in_quotes(rest, true, true),
            (Self::Script, '/') => pattern(before, rest),
            (Self::Cpp, '\'') if is_in_a_number() => None,
            (Self::Settings, '"' | '\'') => in_quotes(rest, false, false),
            (_, '"' | '\'') => in_quotes(rest, false, true),
            _ => None,
        }
    }
}
