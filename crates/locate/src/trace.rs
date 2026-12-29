use rewrite::Position;

const FUNCTION: &str = "wasm-function[";
const OFFSET: &str = "]:0x";
const FROM_A_FILE: &str = ".wasm:";

#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Trace(pub(crate) Vec<Position>);

impl Trace {
    pub fn of(stack: &str) -> Self {
        Self(stack.lines().filter_map(position).collect())
    }

    pub fn below_the_engine(stack: &str) -> Self {
        let is_script = |line: &&str| !line.contains(FUNCTION);
        Self(stack.lines().skip_while(is_script).skip(1).filter_map(position).collect())
    }
}

fn position(line: &str) -> Option<Position> {
    let (before, after) = line.rsplit_once(FUNCTION)?;
    if before.ends_with(FROM_A_FILE) {
        return None;
    }
    if let Some((_, offset)) = after.split_once(OFFSET) {
        let digits = offset.split(|c: char| !c.is_ascii_hexdigit()).next()?;
        return u32::from_str_radix(digits, 16).ok().map(Position::Byte);
    }
    after.split_once(']')?.0.parse().ok().map(Position::Function)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHROME: &str = "RuntimeError: unreachable
    at http://localhost:5173/assets/runner-1a23c6f2.wasm:wasm-function[508]:0x55fd8
    at wasm://wasm/1a23c6f2:wasm-function[1]:0x4d
    at total (wasm://wasm/1a23c6f2:wasm-function[2]:0x57)
    at runProgram (http://localhost:5173/src/workers/runner.js:67:49)";

    const FIREFOX: &str = "@http://localhost:5173/assets/runner-1a23c6f2.wasm:wasm-function[508]:0x55fd8
@http://localhost:5173/src/workers/runner.js line 5 > WebAssembly.instantiate:wasm-function[1]:0x4d
total@http://localhost:5173/src/workers/runner.js line 5 > WebAssembly.Module:wasm-function[2]:0x57
runProgram@http://localhost:5173/src/workers/runner.js:67:49
";

    const SAFARI: &str = "1@wasm-function[1]
total@wasm-function[2]
<?>.wasm-function[3]@[wasm code]
runProgram@http://localhost:5173/src/workers/runner.js:67:49";

    #[test]
    fn chrome_and_firefox_say_where_and_safari_only_in_which_function() {
        assert_eq!(Trace::of(CHROME).0, [Position::Byte(0x4D), Position::Byte(0x57)]);
        assert_eq!(Trace::of(FIREFOX).0, [Position::Byte(0x4D), Position::Byte(0x57)]);
        assert_eq!(Trace::of(SAFARI).0, [Position::Function(1), Position::Function(2), Position::Function(3)]);
    }

    #[test]
    fn the_engine_is_the_first_call_when_it_asks_where_the_program_is() {
        assert_eq!(Trace::below_the_engine(CHROME), Trace::of(CHROME));
        assert_eq!(Trace::below_the_engine(FIREFOX), Trace::of(FIREFOX));
        assert_eq!(Trace::below_the_engine(SAFARI).0, [Position::Function(2), Position::Function(3)]);
        assert_eq!(Trace::below_the_engine("runProgram@http://localhost:5173/program.js:67:49"), Trace::default());
    }

    #[test]
    fn the_engines_own_calls_are_left_out() {
        let engine = "at f (https://skeletal.pages.dev/assets/runner-Dk3.wasm:wasm-function[7]:0x4d)";
        assert_eq!(Trace::of(engine), Trace::default());
    }

    #[test]
    fn anything_else_is_no_place() {
        for line in
            ["", "wasm-function[", "wasm-function[]", "wasm-function[x]", "wasm-function[99999999999]", "a:0x4d"]
        {
            assert_eq!(Trace::of(line), Trace::default());
        }
        assert_eq!(Trace::of("wasm-function[1]:0xfffffffff"), Trace::default());
    }
}
