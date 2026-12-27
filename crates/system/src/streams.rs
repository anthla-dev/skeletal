#[derive(Debug)]
pub(crate) struct Output {
    kept: Vec<u8>,
    total: usize,
    limit: usize,
    wanted: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OverTheLimit;

impl Output {
    pub(crate) fn new(limit: usize, wanted: usize) -> Self {
        Self { kept: Vec::new(), total: 0, limit, wanted }
    }

    pub(crate) fn total(&self) -> usize {
        self.total
    }

    pub(crate) fn kept(&self) -> &[u8] {
        self.kept.get(..self.wanted).unwrap_or(&self.kept)
    }

    pub(crate) fn add(&mut self, count: usize) -> Result<Option<&mut [u8]>, OverTheLimit> {
        self.total = self.total.saturating_add(count);
        if self.total > self.limit {
            return Err(OverTheLimit);
        }
        if self.kept.len() >= self.wanted {
            return Ok(None);
        }
        let start = self.kept.len();
        self.kept.resize(start + count, 0);
        Ok(self.kept.get_mut(start..))
    }

    pub(crate) fn drop_last(&mut self, count: usize) {
        self.kept.truncate(self.kept.len().saturating_sub(count));
        self.total = self.total.saturating_sub(count);
    }
}

#[derive(Debug, Default)]
pub(crate) struct Scratch(Vec<u8>);

impl Scratch {
    pub(crate) fn first(&mut self, length: usize) -> &mut [u8] {
        if self.0.len() < length {
            self.0.resize(length, 0);
        }
        self.0.get_mut(..length).unwrap_or_default()
    }
}

#[derive(Debug)]
pub(crate) struct LastBytes {
    ring: Vec<u8>,
    most: usize,
    next: usize,
}

impl LastBytes {
    pub(crate) fn new(most: usize) -> Self {
        Self { ring: Vec::new(), most, next: 0 }
    }

    pub(crate) fn most(&self) -> usize {
        self.most
    }

    pub(crate) fn push(&mut self, bytes: &[u8]) {
        let mut left = bytes.get(bytes.len().saturating_sub(self.most)..).unwrap_or_default();
        let growing = left.len().min(self.most - self.ring.len());
        let (first, rest) = left.split_at_checked(growing).unwrap_or((left, &[]));
        self.ring.extend_from_slice(first);
        left = rest;
        while !left.is_empty() {
            let slots = self.ring.get_mut(self.next..).unwrap_or_default();
            let count = slots.len().min(left.len());
            let (now, later) = left.split_at_checked(count).unwrap_or((left, &[]));
            if let Some(slots) = slots.get_mut(..count) {
                slots.copy_from_slice(now);
            }
            self.next = (self.next + count) % self.most;
            left = later;
        }
    }

    pub(crate) fn read(&self) -> Vec<u8> {
        let (newer, older) = self.ring.split_at_checked(self.next).unwrap_or((&[], &self.ring));
        [older, newer].concat()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn output_is_counted_after_no_more_of_it_is_kept() {
        let mut output = Output::new(10, 4);
        output.add(3).unwrap().unwrap().copy_from_slice(b"abc");
        output.add(3).unwrap().unwrap().copy_from_slice(b"def");
        assert_eq!(output.add(4), Ok(None));
        assert_eq!((output.kept(), output.total()), (b"abcd".as_slice(), 10));
        assert_eq!(output.add(1), Err(OverTheLimit));
    }

    proptest! {
        #[test]
        fn only_the_last_bytes_stay_whatever_the_size_of_each_write(
            writes in prop::collection::vec(prop::collection::vec(any::<u8>(), 0..30), 0..12), most in 1..20usize
        ) {
            let mut last = LastBytes::new(most);
            for bytes in &writes {
                last.push(bytes);
            }
            let all = writes.concat();
            prop_assert_eq!(last.read(), all[all.len().saturating_sub(most)..].to_vec());
        }
    }
}
