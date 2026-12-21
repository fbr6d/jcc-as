use crate::consts::*;

#[derive(Debug, PartialEq)]
pub struct Lexeme {
    pub chunk: RawKind,
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, PartialEq)]
pub enum RawKind {
    Indet(String),
    Quote(String),
    Char(char),
    Num(String),
    Punct(char),
    Comment(String),
    LineEnd,
}

#[derive(Debug, PartialEq)]
pub struct Tokenizer {
    pub original: Vec<char>,
    pub line: usize,
    pub col: usize,
    pub index: usize,
}

impl Tokenizer {
    pub fn new(original: String) -> Self {
        Self {
            original: original.chars().collect(),
            line: 1,
            col: 1,
            index: 0,
        }
    }

    pub fn peek(&self) -> Option<&char> {
        self.original.get(self.index)
    }
    pub fn tokenize(&mut self) -> Vec<Lexeme> {
        let mut out = Vec::new();

        while let Some(chr) = self.peek() {
            match *chr {
                '"' => todo!(),
                '\'' => todo!(),
                '#' => todo!(),
                'a'..='z' | _ => todo!(),
            }
        }
        out
    }
}
