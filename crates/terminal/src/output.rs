use common::text::{first_units, units};

#[derive(Debug)]
pub(crate) enum Output {
    Terminal { left: usize, is_cut: bool },
    File(FileOutput),
}

#[derive(Debug)]
pub(crate) struct FileOutput {
    pub(crate) name: String,
    pub(crate) text: String,
    pub(crate) room: usize,
    pub(crate) is_cut: bool,
    pub(crate) problem: u32,
    size: usize,
}

impl FileOutput {
    pub(crate) fn new(name: &str, before: &str, room: usize, problem: u32) -> Self {
        let text = first_units(before, room);
        Self { name: name.into(), text: text.into(), room, is_cut: false, problem, size: units(text) }
    }

    pub(crate) fn add(&mut self, text: &str) {
        if self.is_cut {
            return;
        }
        let kept = first_units(text, self.room - self.size);
        self.is_cut = kept.len() < text.len();
        self.size += units(kept);
        self.text.push_str(kept);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_takes_what_fits_and_nothing_after_the_first_cut() {
        let mut output = FileOutput::new("out", "12345", 9, 0);
        output.add("é");
        assert_eq!((output.text.as_str(), output.is_cut), ("12345é", false));
        output.add("😀😀");
        output.add("x");
        assert_eq!((output.text.as_str(), output.is_cut), ("12345é😀", true));
        assert_eq!(FileOutput::new("out", "12345", 3, 0).text, "123");
    }
}
