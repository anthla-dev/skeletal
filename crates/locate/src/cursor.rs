const MORE: u8 = 0x80;
const NEGATIVE: u8 = 0x40;

#[derive(Debug, Clone)]
pub(crate) struct Cursor<'a> {
    all: &'a [u8],
    at: usize,
}

impl<'a> Cursor<'a> {
    pub(crate) fn new(all: &'a [u8], at: usize) -> Self {
        Self { all, at }
    }

    pub(crate) fn position(&self) -> usize {
        self.at
    }

    pub(crate) fn is_done(&self) -> bool {
        self.at >= self.all.len()
    }

    pub(crate) fn until(&self, end: usize) -> Option<Self> {
        Some(Self { all: self.all.get(..end)?, at: self.at })
    }

    pub(crate) fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(count)?;
        let taken = self.all.get(self.at..end)?;
        self.at = end;
        Some(taken)
    }

    pub(crate) fn skip(&mut self, count: u64) -> Option<()> {
        self.take(usize::try_from(count).ok()?).map(drop)
    }

    pub(crate) fn byte(&mut self) -> Option<u8> {
        self.take(1)?.first().copied()
    }

    pub(crate) fn number(&mut self, bytes: usize) -> Option<u64> {
        Some(self.take(bytes)?.iter().rev().fold(0, |value, &byte| value << 8 | u64::from(byte)))
    }

    pub(crate) fn half(&mut self) -> Option<u16> {
        self.number(2)?.try_into().ok()
    }

    pub(crate) fn word(&mut self) -> Option<u32> {
        self.number(4)?.try_into().ok()
    }

    pub(crate) fn unsigned(&mut self) -> Option<u64> {
        self.variable().map(|(value, _)| value)
    }

    pub(crate) fn signed(&mut self) -> Option<i64> {
        let (value, unused) = self.variable()?;
        Some(value.cast_signed() << unused >> unused)
    }

    fn variable(&mut self) -> Option<(u64, u32)> {
        let mut value = 0;
        for shift in (0..u64::BITS).step_by(7) {
            let byte = self.byte()?;
            value |= u64::from(byte & !MORE) << shift;
            if byte & MORE == 0 {
                let is_negative = byte & NEGATIVE != 0;
                return Some((value, if is_negative { u64::BITS.saturating_sub(shift + 7) } else { 0 }));
            }
        }
        None
    }

    pub(crate) fn text(&mut self) -> Option<&'a str> {
        let length = self.all.get(self.at..)?.iter().position(|&byte| byte == 0)?;
        let text = self.take(length)?;
        self.skip(1)?;
        str::from_utf8(text).ok()
    }
}
