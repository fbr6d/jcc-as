use crate::lexer::Token;

#[derive(Debug, PartialEq)]
pub struct Line {
    state: LineState,

    label: Vec<Label>,

    statement: Statement,
}

#[derive(Debug, PartialEq)]
pub enum LineState {
    None,
    Instruction,
    Directive,
}

#[derive(Debug, PartialEq)]
pub struct Label {
    name: String,
}

#[derive(Debug, PartialEq)]
pub struct Statement {
    statement_type: StatementType,
}

#[derive(Debug, PartialEq)]
pub enum StatementType {
    None,
    Instruction,
    Directive,
}

#[derive(Debug, PartialEq)]
pub struct Parser {
    tokens: Vec<Token>,
    index: usize,
}

impl Parser {
    pub fn from(tokens: Vec<Token>) -> Self {
        Self { tokens, index: 0 }
    }

    pub fn parse() {
        todo!();
    }
}
