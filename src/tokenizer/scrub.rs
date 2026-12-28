#[derive(Debug, PartialEq)]
pub struct SourceLine {
    pub type_: SourceLineType,
    pub line: usize,
}

#[derive(Debug, PartialEq)]
pub enum SourceLineType {
    LineComment(String),
    CPPLineMaker(String),
    SourcePiece(Vec<SourcePiece>),
}

#[derive(Debug, PartialEq)]
pub struct SourcePiece {
    pub type_: SourcePieceType,
    pub col: usize,
}

#[derive(Debug, PartialEq)]
pub enum SourcePieceType {
    BlockComment(String),
    Comment(String),
    String(String),
    StatementSeparator,
    Any(String),
}

#[derive(Debug, PartialEq)]
pub struct Scrub {
    original: Vec<char>,

    index: usize,

    line: usize,
    col: usize,
}

impl Scrub {
    pub fn from(string: String) -> Self {
        Self {
            original: string.chars().collect(),
            index: 0,
            line: 0,
            col: 0,
        }
    }

    fn peek(&self, displacement: isize) -> char {
        self.original[self
            .index
            .saturating_add_signed(displacement)]
    }

    fn advance(&mut self, displacement: isize) {
        self.index = self
            .index
            .saturating_add_signed(displacement);
    }

    fn starts_with(&self, slice: &[char]) -> bool {
        let original = &self.original[self.index..self.index + slice.len()];

        original == slice
    }

    pub fn scrub(&mut self) -> Vec<SourceLine> {
        let out: Vec<SourceLine> = Vec::new();

        while self.index < self.original.len() {
            let current_char = self.original[self.index];
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_with_test() {
        let scrub = Scrub::from("hello, world".to_string());
        assert!(scrub.starts_with(&['h', 'e']));
    }
}
