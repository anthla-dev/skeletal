#[derive(Debug, Clone, Default)]
pub(crate) struct Screen {
    rows: Vec<Vec<char>>,
    row: usize,
    column: usize,
}

impl Screen {
    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }

    fn line(&mut self) -> &mut Vec<char> {
        if self.rows.len() <= self.row {
            self.rows.resize(self.row + 1, Vec::new());
        }
        &mut self.rows[self.row]
    }

    fn show(&mut self, shown: char) {
        let column = self.column;
        let line = self.line();
        line.resize(line.len().max(column + 1), ' ');
        line[column] = shown;
        self.column += 1;
    }

    fn obey(&mut self, code: &str, command: char) {
        let times = code.split(';').next().and_then(|times| times.parse().ok()).unwrap_or(1);
        let column = self.column;
        match command {
            'A' => self.row = self.row.saturating_sub(times),
            'C' => self.column += times,
            'J' => {
                self.line().truncate(column);
                self.rows.truncate(self.row + 1);
            }
            'K' => self.line().truncate(column),
            _ => {}
        }
    }

    pub(crate) fn write(&mut self, text: &str) {
        let mut rest = text;
        while let Some(next) = rest.chars().next() {
            rest = &rest[next.len_utf8()..];
            match next {
                '\x1b' => {
                    let code = rest.strip_prefix('[').unwrap();
                    let end = code.find(|c: char| !c.is_ascii_digit() && c != ';').unwrap();
                    self.obey(&code[..end], code[end..].chars().next().unwrap());
                    rest = &code[end + 1..];
                }
                '\r' => self.column = 0,
                '\n' => {
                    self.row += 1;
                    self.column = 0;
                    self.line();
                }
                '\x08' => self.column = self.column.saturating_sub(1),
                shown => self.show(shown),
            }
        }
    }

    pub(crate) fn column(&self) -> usize {
        self.column
    }

    pub(crate) fn lines(&self) -> Vec<String> {
        self.rows.iter().map(|row| row.iter().collect::<String>().trim_end().into()).collect()
    }
}
