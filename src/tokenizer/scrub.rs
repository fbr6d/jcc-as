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
            line: 1,
            col: 1,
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
        if self.index + slice.len() > self.original.len() {
            false
        } else {
            let original = &self.original[self.index..self.index + slice.len()];

            original == slice
        }
    }

    fn is_whitespace(&self, displacement: isize) -> bool {
        self.peek(displacement) == ' '
            || self.peek(displacement) == '\t'
            || self.peek(displacement) == '\r'
    }

    fn remove_whitespace(&self) -> &[char] {
        let mut displacement = 0;
        while self.is_whitespace(displacement) {
            displacement += 1;
        }

        &self.original[self.index + displacement as usize..]
    }

    fn consume_whitespace(&mut self) {
        while self.is_whitespace(0) {
            self.advance(1);
        }
    }

    pub fn scrub(&mut self) -> Vec<SourceLine> {
        let out: Vec<SourceLine> = Vec::new();

        while self.index < self.original.len() {
            todo!()
        }

        out
    }
}

#[cfg(test)]
mod tests {

    use crate::tokenizer::scrub;

    use super::*;

    #[test]
    fn start_with_test() {
        let mut scrub = Scrub::from("hello, world".to_string());
        assert!(scrub.starts_with(&['h', 'e', 'l']));
        assert!(!scrub.starts_with(&['h', 'e', 'o']));

        scrub.advance(2);

        assert!(scrub.starts_with(&['l', 'l', 'o', ',']));

        scrub.advance(-2);

        assert!(!scrub.starts_with(&[
            'h', 'e', 'l', 'l', 'o', ',', ' ', 'w', 'o', 'r', 'l', 'd', '!'
        ]));
    }

    #[test]
    fn remove_whitespace_test() {
        let scrub = Scrub::from("         \t\t  \r\t  hello".to_string());
        assert_eq!(scrub.remove_whitespace(), &['h', 'e', 'l', 'l', 'o']);
    }

    #[test]
    fn consume_whitespace_test() {
        let mut scrub = Scrub::from("         \t\t  \r\t  hello".to_string());
        scrub.consume_whitespace();
        assert!(scrub.starts_with(&['h', 'e', 'l']));
    }
}
