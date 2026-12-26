#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Malformed {
    EndsEarly,
    NumberTooLarge,
    NotAModule,
    Unsupported(&'static str),
}

pub(crate) type Read<T> = Result<T, Malformed>;

const MORE: u8 = 0x80;
const LONGEST_NUMBER: usize = 10;

#[derive(Debug, Clone)]
pub(crate) struct Reader<'a> {
    all: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    pub(crate) fn new(all: &'a [u8]) -> Self {
        Self { all, at: 0 }
    }

    pub(crate) fn position(&self) -> usize {
        self.at
    }

    pub(crate) fn is_done(&self) -> bool {
        self.at >= self.all.len()
    }

    pub(crate) fn rest(&self) -> &'a [u8] {
        self.all.get(self.at..).unwrap_or_default()
    }

    pub(crate) fn since(&self, start: usize) -> &'a [u8] {
        self.all.get(start..self.at).unwrap_or_default()
    }

    pub(crate) fn byte(&mut self) -> Read<u8> {
        let byte = *self.all.get(self.at).ok_or(Malformed::EndsEarly)?;
        self.at += 1;
        Ok(byte)
    }

    pub(crate) fn take(&mut self, count: usize) -> Read<&'a [u8]> {
        let taken = self.rest().get(..count).ok_or(Malformed::EndsEarly)?;
        self.at += count;
        Ok(taken)
    }

    pub(crate) fn unsigned(&mut self) -> Read<u32> {
        let mut value = 0;
        for shift in (0..32).step_by(7) {
            let byte = self.byte()?;
            let part = u32::from(byte & !MORE);
            if shift == 28 && part > 0x0F {
                break;
            }
            value |= part << shift;
            if byte & MORE == 0 {
                return Ok(value);
            }
        }
        Err(Malformed::NumberTooLarge)
    }

    pub(crate) fn signed(&mut self) -> Read<i32> {
        let mut value = 0_i64;
        for shift in (0..35).step_by(7) {
            let byte = self.byte()?;
            value |= i64::from(byte & !MORE) << shift;
            if byte & MORE == 0 {
                let unused = 64 - 7 - shift;
                return i32::try_from(value << unused >> unused).map_err(|_| Malformed::NumberTooLarge);
            }
        }
        Err(Malformed::NumberTooLarge)
    }

    pub(crate) fn skip_number(&mut self) -> Read<()> {
        for _ in 0..LONGEST_NUMBER {
            if self.byte()? & MORE == 0 {
                return Ok(());
            }
        }
        Err(Malformed::NumberTooLarge)
    }

    pub(crate) fn sized(&mut self) -> Read<&'a [u8]> {
        let size = self.unsigned()?;
        self.take(size as usize)
    }

    pub(crate) fn list<T>(&mut self, mut item: impl FnMut(&mut Self) -> Read<T>) -> Read<Vec<T>> {
        let count = self.unsigned()? as usize;
        let mut items = Vec::with_capacity(count.min(self.rest().len()));
        for _ in 0..count {
            items.push(item(self)?);
        }
        Ok(items)
    }
}
