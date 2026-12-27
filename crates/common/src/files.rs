pub const SOURCE: &str = "main.cpp";
pub const FIRST_INPUT: &str = "in1";
pub const TOOLS_CACHE: &str = "skeletal-tools";

pub fn without_dot_slash(name: &str) -> &str {
    name.strip_prefix("./").unwrap_or(name)
}
