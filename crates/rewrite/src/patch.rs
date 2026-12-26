use std::ops::Range;

use crate::code::{Emit, unsigned_size};

#[derive(Debug, Clone)]
struct Edit {
    replaced: Range<usize>,
    by: Range<usize>,
}

#[derive(Debug, Clone)]
pub(crate) struct Patch<'a> {
    source: &'a [u8],
    added: Vec<u8>,
    edits: Vec<Edit>,
}

impl<'a> Patch<'a> {
    pub(crate) fn new(source: &'a [u8]) -> Self {
        Self { source, added: Vec::new(), edits: Vec::new() }
    }

    pub(crate) fn replace(&mut self, replaced: Range<usize>, by: &[u8]) {
        let start = self.added.len();
        self.added.extend_from_slice(by);
        self.edits.push(Edit { replaced, by: start..self.added.len() });
    }

    pub(crate) fn insert(&mut self, at: usize, bytes: &[u8]) {
        self.replace(at..at, bytes);
    }

    pub(crate) fn size(&self) -> usize {
        let (gone, new) =
            self.edits.iter().fold((0, 0), |(gone, new), edit| (gone + edit.replaced.len(), new + edit.by.len()));
        self.source.len() + new - gone
    }

    pub(crate) fn write_sized(&self, out: &mut Vec<u8>) {
        let size = self.size();
        let prefix = u32::try_from(size).unwrap_or(u32::MAX);
        out.reserve(size + unsigned_size(prefix));
        out.unsigned(prefix);
        self.write(out);
    }

    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        let mut copied = 0;
        for Edit { replaced, by } in &self.edits {
            out.extend_from_slice(self.source.get(copied..replaced.start).unwrap_or_default());
            out.extend_from_slice(self.added.get(by.clone()).unwrap_or_default());
            copied = replaced.end;
        }
        out.extend_from_slice(self.source.get(copied..).unwrap_or_default());
    }

    pub(crate) fn origin(&self, at: usize) -> usize {
        let (mut copied, mut written) = (0, 0);
        for Edit { replaced, by } in &self.edits {
            let start = written + replaced.start - copied;
            if at < start {
                break;
            }
            if at < start + by.len() {
                return replaced.start;
            }
            (copied, written) = (replaced.end, start + by.len());
        }
        copied + at - written
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_byte_knows_where_it_came_from() {
        let mut patch = Patch::new(b"abcdef");
        patch.insert(1, b"12");
        patch.replace(2..4, b"345");
        patch.replace(4..5, b"");
        let mut out = Vec::new();
        patch.write(&mut out);
        assert_eq!(out, b"a12b345f");
        assert_eq!((0..=out.len()).map(|at| patch.origin(at)).collect::<Vec<_>>(), [0, 1, 1, 1, 2, 2, 2, 5, 6]);
    }
}
