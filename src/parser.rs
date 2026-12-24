use crate::error;
use crate::expression::*;
use crate::lexer::*;
use crate::names::*;

#[derive(Debug, PartialEq)]
pub struct Line {
    pub label: Vec<Label>,

    pub statement: StatementType,
}

#[derive(Debug, PartialEq)]
pub struct Label {
    pub name: String,
}

#[derive(Debug, PartialEq)]
pub enum StatementType {
    None,
    Instruction(Instruction),
    Directive(Directive),
}

#[derive(Debug, PartialEq)]
pub struct Instruction {
    pub mnemonic: MnemonicName,
    pub operand_list: Vec<OperandType>,
}

#[derive(Debug, PartialEq)]
pub struct Directive {}

#[derive(Debug, PartialEq)]
pub enum OperandType {
    Register(RegisterName),
    Immediate(Immediate),
    Memory,
}

#[derive(Debug, PartialEq)]
pub struct Immediate {
    offsetflat: bool,
    address_expr: Box<AddressExpr>,
}

#[derive(Debug, PartialEq)]
pub enum RelocsuffixType {
    None,
    Plt,
    Gotpcrel,
    Tpoff,
    Gottpoff,
}

#[derive(Debug, PartialEq)]
pub struct Parser {
    pub tokens: Vec<Token>,
    pub index: usize,
}

impl Parser {
    pub fn from(tokens: Vec<Token>) -> Self {
        Self { tokens, index: 0 }
    }

    pub fn peek(&self, displacement: isize) -> Option<&Token> {
        self.tokens.get(
            self.index
                .checked_add_signed(displacement)?,
        )
    }

    pub fn advance(&mut self, displacement: isize) -> Option<usize> {
        self.index = self
            .index
            .checked_add_signed(displacement)?;

        Some(self.index)
    }

    pub fn handle_label(&mut self) -> Vec<Label> {
        let mut out = Vec::new();

        while let Some(token) = self.peek(0) {
            let name = match &token.token_type {
                TokenType::Label(label) => {
                    let label = label.clone();
                    self.advance(1);
                    label
                }

                _ => {
                    break;
                }
            };

            out.push(Label { name });
        }

        out
    }

    pub fn handle_line(&mut self) {
        if let Some(token) = self.peek(0) {
            match &token.token_type {
                TokenType::Label(_) => todo!(),
                TokenType::Directive(_) => todo!(),
                TokenType::Mnemonic(_) => todo!(),

                _ => error(token.line, token.col, "parser: invalid token"),
            }
        }
    }

    pub fn parse(&mut self) -> Vec<Line> {
        self.handle_line();

        todo!()
    }
}
