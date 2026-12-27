pub const SOURCE: &str = "main.cpp";
pub const CHECKER: &str = "checker.cpp";
pub const INTERACTOR: &str = "interactor.cpp";
pub const FIRST_INPUT: &str = "in1";
pub const TOOLS_CACHE: &str = "skeletal-tools";

pub const CHECKER_EXAMPLE: &str = include_str!("../../../cpp/examples/checker.cpp");
pub const INTERACTOR_EXAMPLE: &str = include_str!("../../../cpp/examples/interactor.cpp");

pub fn without_dot_slash(name: &str) -> &str {
    name.strip_prefix("./").unwrap_or(name)
}
