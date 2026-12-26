use crate::parser::*;

#[derive(Debug, PartialEq)]
pub struct Assembler {
    pub lines: Vec<Line>,
    pub bytestream: Vec<u8>,
    pub index: usize,
}

impl Assembler {
}
