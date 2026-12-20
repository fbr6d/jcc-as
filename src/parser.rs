use crate::error;
use crate::token::TokenType::Plt;
use crate::token::*;
use std::collections::VecDeque;

#[derive(Debug, PartialEq)]
pub struct Line {
    pub label: Vec<Label>,
    pub statement: Statement,
}

#[derive(Debug, PartialEq)]
pub struct Label {
    pub symbol: String,
}

#[derive(Debug, PartialEq)]
pub enum Completed<T> {
    Complete(T),
    InCompl(T),
}

#[derive(Debug, PartialEq)]
pub enum Statement {
    Instruction(InstructionStatement),
    Directive(DirectiveStatement),
    Rep,
    None,
}

#[derive(Debug, PartialEq)]
pub struct InstructionStatement {
    pub completed: bool,
    pub mnemonic: Mnemonic,
    pub operand_list: Vec<Operand>,
}

#[derive(Debug, PartialEq)]
pub struct DirectiveStatement {
    pub completed: bool,
    pub directive: Directive,
}

#[derive(Debug, PartialEq)]
pub enum Operand {
    Register(Register),
    Immediate(Immediate),
    Memory(Memory),
}

#[derive(Debug, PartialEq)]
pub struct Immediate {
    pub offset_flat: bool,
    pub address_expr: AddressExpr,
}

#[derive(Debug, PartialEq)]
pub struct Memory {
    pub size: Size,
    pub address: Address,
}

#[derive(Debug, PartialEq)]
pub struct AddressExpr {}

#[derive(Debug, PartialEq)]
pub struct Address {}

#[derive(Debug, PartialEq)]
pub enum Mode {
    Instruction,
    Directive,
    None,
}

#[derive(Debug, PartialEq)]
pub struct Parser {
    pub tokens: Vec<Token>,
    pub line: Vec<Line>,
    pub symbol: String,
    pub mode: Mode,
    pub index: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            line: Vec::new(),
            symbol: String::new(),
            mode: Mode::None,
            index: 0,
        }
    }

    // pub fn peek(&self) -> Token {
    //     self.tokens[self.index].clone()
    // }
    //
    // pub fn consume(&mut self) -> Token {
    //     let out = self.peek();
    //     self.index += 1;
    //     out
    // }
    //
    // pub fn consume_throw(&mut self) {
    //     self.index += 1;
    // }

    pub fn parse(&mut self) -> Vec<Line> {
        let mut out = Vec::new();
        let mut label: Vec<Label> = Vec::new();

        let mut instruction = InstructionStatement {
            completed: false,
            mnemonic: Mnemonic::None,
            operand_list: Vec::new(),
        };

        let mut directive = DirectiveStatement {
            completed: false,
            directive: Directive::None,
        };

        for token in &self.tokens {
            match &token.t_type {
                TokenType::Noprefix => {
                    if self.mode == Mode::Instruction {
                        error(token.line, token.col, "current mode is directive");
                    }
                    if self.mode == Mode::Directive
                        && !directive.completed
                        && directive.directive == Directive::IntelSyntax
                    {
                        directive.completed = true;
                    } else {
                        error(token.line, token.col, "'.intel_syntax' is not found");
                    }
                }
                TokenType::Rep => {
                    todo!();
                }
                TokenType::Name(name) => {
                    self.symbol = name.clone();
                }
                TokenType::Mnemonic(mne) => {
                    todo!();
                }
                TokenType::Directive(dir) => {
                    if self.mode == Mode::None {
                        self.mode = Mode::Directive;
                        directive.directive = dir.clone();
                    } else {
                        error(
                            token.line,
                            token.col,
                            "statement can contain only one of instruction or directive",
                        );
                    }
                }
                TokenType::Register(reg) => {
                    todo!();
                }
                TokenType::Offset => {
                    todo!();
                }
                TokenType::Flat => {
                    todo!();
                }
                TokenType::Num(num) => {
                    todo!();
                }
                TokenType::Char(chr) => {
                    todo!();
                }
                TokenType::Quote(quote) => {
                    self.symbol = quote.clone();
                }
                TokenType::Size(size) => {
                    todo!();
                }
                TokenType::Ptr => {
                    todo!();
                }
                TokenType::Plt => {
                    todo!();
                }
                TokenType::Gotpcrel => {
                    todo!();
                }
                TokenType::Tpoff => {
                    todo!();
                }
                TokenType::Gottpoff => {
                    todo!();
                }
                TokenType::Fs => {
                    todo!();
                }
                TokenType::Comma => {
                    todo!();
                }
                TokenType::Colon => {
                    todo!();
                }
                TokenType::At => {
                    todo!();
                }
                TokenType::Asterisk => {
                    todo!();
                }
                TokenType::Hash => {
                    todo!();
                }
                TokenType::Plus => {
                    todo!();
                }
                TokenType::Minus => {
                    todo!();
                }
                TokenType::Percent => {
                    todo!();
                }
                TokenType::BracketOpen => {
                    todo!();
                }
                TokenType::BracketClose => {
                    todo!();
                }
                TokenType::ParentOpen => {
                    todo!();
                }
                TokenType::ParentClose => {
                    todo!();
                }
                TokenType::LineEnd => {
                    if self.mode == Mode::Directive {
                        out.push(Line {
                            label,
                            statement: Statement::Directive(directive),
                        });
                    } else if self.mode == Mode::Instruction {
                        out.push(Line {
                            label,
                            statement: Statement::Instruction(instruction),
                        });
                    }

                    self.mode = Mode::None;
                    self.symbol = String::new();

                    label = Vec::new();
                    instruction = InstructionStatement {
                        completed: false,
                        mnemonic: Mnemonic::None,
                        operand_list: Vec::new(),
                    };

                    directive = DirectiveStatement {
                        completed: false,
                        directive: Directive::None,
                    };
                }
                TokenType::WhiteSpace => {
                    continue;
                }
                TokenType::Unknown(_) => {
                    continue;
                }
            }
        }

        out
    }
}
