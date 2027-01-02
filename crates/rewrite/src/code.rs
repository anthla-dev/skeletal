use crate::index::{Function, Global, Index, Rewritten, Type};

pub(crate) const FUNCTION: u8 = 0;
pub(crate) const TABLE: u8 = 1;
pub(crate) const MEMORY: u8 = 2;
pub(crate) const GLOBAL: u8 = 3;
pub(crate) const OF_FUNCTIONS: u8 = 0x70;

pub(crate) const I32: u8 = 0x7F;
pub(crate) const I64: u8 = 0x7E;
pub(crate) const F32: u8 = 0x7D;
pub(crate) const F64: u8 = 0x7C;
const NO_RESULT: u8 = 0x40;

pub(crate) const UNREACHABLE: u8 = 0x00;
pub(crate) const NOP: u8 = 0x01;
pub(crate) const BLOCK: u8 = 0x02;
pub(crate) const LOOP: u8 = 0x03;
pub(crate) const IF: u8 = 0x04;
pub(crate) const ELSE: u8 = 0x05;
pub(crate) const THROW: u8 = 0x08;
pub(crate) const THROW_REF: u8 = 0x0A;
pub(crate) const END: u8 = 0x0B;
pub(crate) const BRANCH: u8 = 0x0C;
pub(crate) const RETURN: u8 = 0x0F;
pub(crate) const CALL: u8 = 0x10;
pub(crate) const CALL_INDIRECT: u8 = 0x11;
pub(crate) const RETURN_CALL: u8 = 0x12;
pub(crate) const RETURN_CALL_INDIRECT: u8 = 0x13;
const SELECT: u8 = 0x1B;
pub(crate) const TRY_TABLE: u8 = 0x1F;
pub(crate) const LOCAL_GET: u8 = 0x20;
const LOCAL_SET: u8 = 0x21;
pub(crate) const LOCAL_TEE: u8 = 0x22;
const GLOBAL_GET: u8 = 0x23;
pub(crate) const GLOBAL_SET: u8 = 0x24;
pub(crate) const MEMORY_SIZE: u8 = 0x3F;
pub(crate) const MEMORY_GROW: u8 = 0x40;
pub(crate) const BULK: u8 = 0xFC;
pub(crate) const MEMORY_COPY: u32 = 10;
pub(crate) const MEMORY_FILL: u32 = 11;
pub(crate) const TABLE_INIT: u32 = 12;
const FIRST_MEMORY: u32 = 0;
pub(crate) const I32_CONST: u8 = 0x41;
pub(crate) const I64_CONST: u8 = 0x42;
pub(crate) const F64_CONST: u8 = 0x44;
const I32_IS_ZERO: u8 = 0x45;
const I32_DIFFERS: u8 = 0x47;
const I32_LESS: u8 = 0x48;
const I32_GREATER_UNSIGNED: u8 = 0x4B;
pub(crate) const I32_ADD: u8 = 0x6A;
const I32_SUBTRACT: u8 = 0x6B;
const I32_OR: u8 = 0x72;
const I32_SHIFT_RIGHT: u8 = 0x76;
pub(crate) const REF_FUNC: u8 = 0xD2;

pub(crate) trait Emit {
    fn unsigned(&mut self, value: u32);
    fn signed(&mut self, value: i32);
    fn text(&mut self, text: &str);
    fn sized(&mut self, bytes: &[u8]);
}

impl Emit for Vec<u8> {
    fn unsigned(&mut self, mut value: u32) {
        while value > 0x7F {
            self.push(lowest_seven_bits(value) | 0x80);
            value >>= 7;
        }
        self.push(lowest_seven_bits(value));
    }

    fn signed(&mut self, mut value: i32) {
        while !(-0x40..0x40).contains(&value) {
            self.push(lowest_seven_bits(value.cast_unsigned()) | 0x80);
            value >>= 7;
        }
        self.push(lowest_seven_bits(value.cast_unsigned()));
    }

    fn text(&mut self, text: &str) {
        self.sized(text.as_bytes());
    }

    fn sized(&mut self, bytes: &[u8]) {
        self.unsigned(length(bytes));
        self.extend_from_slice(bytes);
    }
}

fn lowest_seven_bits(value: u32) -> u8 {
    value.to_le_bytes()[0] & 0x7F
}

pub(crate) fn length<T>(items: &[T]) -> u32 {
    u32::try_from(items.len()).unwrap_or(u32::MAX)
}

pub(crate) const fn unsigned_size(value: u32) -> usize {
    match value {
        0..0x80 => 1,
        0x80..0x4000 => 2,
        0x4000..0x20_0000 => 3,
        0x20_0000..0x1000_0000 => 4,
        _ => 5,
    }
}

#[derive(Debug, Default, Clone)]
pub(crate) struct Code(Vec<u8>);

impl From<Vec<u8>> for Code {
    fn from(written: Vec<u8>) -> Self {
        Self(written)
    }
}

impl Code {
    pub(crate) fn bytes(self) -> Vec<u8> {
        self.0
    }

    pub(crate) fn copied(self, code: &[u8]) -> Self {
        let mut all = self;
        all.0.extend_from_slice(code);
        all
    }

    fn op(mut self, op: u8) -> Self {
        self.0.push(op);
        self
    }

    fn with(mut self, op: u8, number: u32) -> Self {
        self.0.push(op);
        self.0.unsigned(number);
        self
    }

    pub(crate) fn one_local(self, value_type: u8) -> Self {
        self.op(1).op(1).op(value_type)
    }

    pub(crate) fn number(self, number: u32) -> Self {
        let mut code = self;
        code.0.unsigned(number);
        code
    }

    pub(crate) fn get_local(self, local: u32) -> Self {
        self.with(LOCAL_GET, local)
    }

    pub(crate) fn set_local(self, local: u32) -> Self {
        self.with(LOCAL_SET, local)
    }

    pub(crate) fn tee_local(self, local: u32) -> Self {
        self.with(LOCAL_TEE, local)
    }

    pub(crate) fn get(self, global: Index<Global, Rewritten>) -> Self {
        self.with(GLOBAL_GET, global.number())
    }

    pub(crate) fn set(self, global: Index<Global, Rewritten>) -> Self {
        self.with(GLOBAL_SET, global.number())
    }

    pub(crate) fn constant(self, value: i32) -> Self {
        let mut code = self.op(I32_CONST);
        code.0.signed(value);
        code
    }

    pub(crate) fn call(self, function: Index<Function, Rewritten>, parameters: u32) -> Self {
        (0..parameters).fold(self, Self::get_local).with(CALL, function.number())
    }

    pub(crate) fn call_through(self, table: u32, of: Index<Type, Rewritten>) -> Self {
        self.with(CALL_INDIRECT, of.number()).number(table)
    }

    pub(crate) fn add(self) -> Self {
        self.op(I32_ADD)
    }

    pub(crate) fn subtract(self) -> Self {
        self.op(I32_SUBTRACT)
    }

    pub(crate) fn or(self) -> Self {
        self.op(I32_OR)
    }

    pub(crate) fn shift_right(self) -> Self {
        self.op(I32_SHIFT_RIGHT)
    }

    pub(crate) fn memory(self, op: u8, align: u32, offset: u32) -> Self {
        self.with(op, align).number(offset)
    }

    pub(crate) fn memory_size(self) -> Self {
        self.with(MEMORY_SIZE, FIRST_MEMORY)
    }

    pub(crate) fn memory_grow(self) -> Self {
        self.with(MEMORY_GROW, FIRST_MEMORY)
    }

    pub(crate) fn memory_copy(self) -> Self {
        self.with(BULK, MEMORY_COPY).number(FIRST_MEMORY).number(FIRST_MEMORY)
    }

    pub(crate) fn memory_fill(self) -> Self {
        self.with(BULK, MEMORY_FILL).number(FIRST_MEMORY)
    }

    pub(crate) fn fill_table(self, segment: u32, table: u32) -> Self {
        self.with(BULK, TABLE_INIT).number(segment).number(table)
    }

    pub(crate) fn choose_if_different(self) -> Self {
        self.op(I32_DIFFERS).op(SELECT)
    }

    pub(crate) fn when_zero(self) -> Self {
        self.op(I32_IS_ZERO).when_not_zero()
    }

    pub(crate) fn when_not_zero(self) -> Self {
        self.op(IF).op(NO_RESULT)
    }

    pub(crate) fn when_less(self) -> Self {
        self.op(I32_LESS).op(IF).op(NO_RESULT)
    }

    pub(crate) fn when_greater_unsigned(self, result: Option<u8>) -> Self {
        self.op(I32_GREATER_UNSIGNED).op(IF).op(result.unwrap_or(NO_RESULT))
    }

    pub(crate) fn otherwise(self) -> Self {
        self.op(ELSE)
    }

    pub(crate) fn unreachable(self) -> Self {
        self.op(UNREACHABLE)
    }

    pub(crate) fn end(self) -> Self {
        self.op(END)
    }
}

pub(crate) fn import(out: &mut Vec<u8>, module: &str, name: &str, of: Index<Type, Rewritten>) {
    out.text(module);
    out.text(name);
    out.push(FUNCTION);
    out.unsigned(of.number());
}

pub(crate) fn export(out: &mut Vec<u8>, name: &str, kind: u8, number: u32) {
    out.text(name);
    out.push(kind);
    out.unsigned(number);
}

pub(crate) fn global(out: &mut Vec<u8>, is_mutable: bool, value: i32) {
    out.extend_from_slice(&[I32, is_mutable.into()]);
    out.extend(Code::default().constant(value).end().bytes());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reader::{Malformed, Reader};
    use proptest::prelude::*;

    #[test]
    fn numbers_too_large_for_32_bits_are_refused() {
        assert_eq!(Reader::new(&[0xFF, 0xFF, 0xFF, 0xFF, 0x0F]).unsigned(), Ok(u32::MAX));
        assert_eq!(Reader::new(&[0xFF, 0xFF, 0xFF, 0xFF, 0x1F]).unsigned(), Err(Malformed::NumberTooLarge));
        assert_eq!(Reader::new(&[0x80; 9]).unsigned(), Err(Malformed::NumberTooLarge));
        assert_eq!(Reader::new(&[0x80, 0x80]).unsigned(), Err(Malformed::EndsEarly));
        assert_eq!(Reader::new(&[0x80; 11]).skip_number(), Err(Malformed::NumberTooLarge));
    }

    proptest! {
        #[test]
        fn unsigned_numbers_read_back(value: u32) {
            let mut out = Vec::new();
            out.unsigned(value);
            prop_assert_eq!(out.len(), unsigned_size(value));
            prop_assert_eq!(Reader::new(&out).unsigned(), Ok(value));
        }

        #[test]
        fn signed_numbers_read_back(value: i32) {
            let mut out = Vec::new();
            out.signed(value);
            prop_assert_eq!(Reader::new(&out).signed(), Ok(value));
            prop_assert_eq!(out.len(), wat::parse_str(format!("(module (global i32 (i32.const {value})))")).unwrap().len() - 15);
        }
    }
}
