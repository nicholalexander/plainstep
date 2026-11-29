//! Byte offset -> (1-based line, 1-based char column).

pub struct LineIndex<'a> {
    src: &'a str,
    /// Byte offset of the start of each line.
    starts: Vec<usize>,
}

impl<'a> LineIndex<'a> {
    pub fn new(src: &'a str) -> Self {
        let mut starts = vec![0];
        for (i, b) in src.bytes().enumerate() {
            if b == b'\n' {
                starts.push(i + 1);
            }
        }
        LineIndex { src, starts }
    }

    /// 1-based (line, column). Column counts Unicode scalar values from the line start.
    /// Offsets past the end clamp to the end; offsets inside a char round down.
    pub fn position(&self, offset: usize) -> (u32, u32) {
        let mut offset = offset.min(self.src.len());
        while !self.src.is_char_boundary(offset) {
            offset -= 1;
        }
        let line = match self.starts.binary_search(&offset) {
            Ok(i) => i,
            Err(i) => i - 1,
        };
        let start = self.starts[line];
        let col = self.src[start..offset].chars().count();
        (line as u32 + 1, col as u32 + 1)
    }

    /// 1-based line number of a byte offset.
    pub fn line_of(&self, offset: usize) -> u32 {
        self.position(offset).0
    }

    pub fn line_count(&self) -> usize {
        self.starts.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_and_unicode_columns() {
        let src = "ab\n“cd” e\n";
        let li = LineIndex::new(src);
        assert_eq!(li.position(0), (1, 1));
        assert_eq!(li.position(1), (1, 2));
        assert_eq!(li.position(3), (2, 1));
        // 'c' is after a 3-byte curly quote: byte 6, char col 2
        assert_eq!(li.position(6), (2, 2));
        let e = src.find('e').unwrap();
        assert_eq!(li.position(e), (2, 6));
    }
}
