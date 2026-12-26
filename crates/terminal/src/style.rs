pub(crate) const FORGET_LINE: &str = "\r\x1b[K";
pub(crate) const PROMPT: &str = "\x1b[32m$\x1b[0m ";
pub(crate) const PROMPT_CELLS: usize = 2;
pub(crate) const ERASE: &str = "\x08 \x08";

const RESET: &str = "\x1b[0m";

pub(crate) fn dim(text: &str) -> String {
    format!("\x1b[90m{text}{RESET}")
}

pub(crate) fn red(text: &str) -> String {
    format!("\x1b[31m{text}{RESET}")
}

pub(crate) fn green(text: &str) -> String {
    format!("\x1b[1;32m{text}{RESET}")
}

pub(crate) fn ends_a_line(text: &str) -> bool {
    text.strip_suffix(RESET).unwrap_or(text).ends_with('\n')
}
