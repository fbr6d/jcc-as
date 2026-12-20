use crate::error;
use crate::token::*;

#[derive(Debug, PartialEq)]
pub struct Line {
    pub label: Vec<Label>,
    pub statement: Statement,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Label {
    pub completed: bool,
    pub symbol: String,
}

#[derive(Debug, PartialEq)]
pub enum Statement {
    Instruction(InstructionStatement),
    Directive(DirectiveStatement),
    Rep,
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
    None,
}

#[derive(Debug, PartialEq)]
pub enum OperandMode {
    Register,
    Immediate,
    Memory,
    None,
}

#[derive(Debug, PartialEq)]
pub struct Immediate {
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
pub struct Expr {}

#[derive(Debug, PartialEq)]
pub enum Mode {
    Label,
    Instruction,
    Rep,
    Directive,
    None,
}

#[derive(Debug, PartialEq)]
pub enum OffsetFlat {
    None,
    Offset,
    OffsetFlat,
    OffsetFlatColon,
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
        let mut label_vec: Vec<Label> = Vec::new();
        let mut label = Label {
            completed: false,
            symbol: String::new(),
        };

        let mut instruction = InstructionStatement {
            completed: false,
            mnemonic: Mnemonic::None,
            operand_list: Vec::new(),
        };

        let mut directive = DirectiveStatement {
            completed: false,
            directive: Directive::None,
        };

        let mut operand_vec: Vec<Operand> = Vec::new();
        let mut operand_mode = OperandMode::None;
        let mut operand = Operand::None;

        let mut offsetflat = OffsetFlat::None;
        let mut immediate = Immediate {
            address_expr: AddressExpr {},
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
                    if self.mode != Mode::None {
                        error(token.line, token.col, "'rep' is not expected");
                    } else {
                        self.mode = Mode::Rep;
                    }
                }
                TokenType::Name(name) => {
                    self.symbol = name.clone();
                    if self.mode == Mode::None {
                        if label.completed {
                            error(token.line, token.col, "symbol already exist");
                        } else {
                            label.completed = false;
                            self.mode = Mode::Label;
                        }
                    }
                }
                TokenType::Mnemonic(mne) => {
                    if self.mode == Mode::Rep {
                        if *mne != Mnemonic::Movsb {
                            error(token.line, token.col, "expect 'movsb'");
                        }
                    } else if self.mode == Mode::None {
                        self.mode = Mode::Instruction;
                        instruction.mnemonic = mne.clone();
                    } else {
                        error(
                            token.line,
                            token.col,
                            "statement can contain only one of instruction or directive",
                        );
                    }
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
                    if self.mode == Mode::Instruction {
                        if operand_mode == OperandMode::None {
                            operand_vec.push(Operand::Register(reg.clone()));
                            operand_mode = OperandMode::None;
                        } else {
                            error(token.line, token.col, "register is not expected");
                        }
                    } else {
                        error(token.line, token.col, "register is not expected");
                    }
                }
                TokenType::Offset => {
                    if self.mode == Mode::Instruction {
                        if operand_mode == OperandMode::None && offsetflat == OffsetFlat::None {
                            operand_mode = OperandMode::Immediate;
                            offsetflat = OffsetFlat::Offset;
                        } else {
                            error(token.line, token.col, "'OFFSET' is not expected");
                        }
                    } else {
                        error(token.line, token.col, "'OFFSET' is not expected");
                    }
                }
                TokenType::Flat => {
                    if self.mode == Mode::Instruction {
                        if operand_mode == OperandMode::None && offsetflat == OffsetFlat::Offset {
                            operand_mode = OperandMode::Immediate;
                            offsetflat = OffsetFlat::OffsetFlat;
                        } else {
                            error(token.line, token.col, "'FLAT' is not expected");
                        }
                    } else {
                        error(token.line, token.col, "'FLAT' is not expected");
                    }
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
                    if self.mode == Mode::Instruction {
                        todo!();
                    }
                }
                TokenType::Colon => {
                    if self.mode == Mode::Label {
                        if label.symbol.is_empty() {
                            error(token.line, token.col, "symbol is empty");
                        } else {
                            label_vec.push(label.clone());
                            label.symbol = String::new();
                            label.completed = true;
                        }
                    } else if self.mode == Mode::Instruction && offsetflat == OffsetFlat::OffsetFlat
                    {
                        offsetflat = OffsetFlat::OffsetFlatColon;
                    }
                }
                TokenType::At => {
                    todo!();
                }
                TokenType::Asterisk => {
                    todo!();
                }
                TokenType::Hash => {
                    continue;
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
                    instruction.operand_list = operand_vec;

                    if self.mode == Mode::Directive {
                        out.push(Line {
                            label: label_vec,
                            statement: Statement::Directive(directive),
                        });
                        println!("{:#?}", out.last().unwrap());
                    } else if self.mode == Mode::Instruction {
                        out.push(Line {
                            label: label_vec,
                            statement: Statement::Instruction(instruction),
                        });
                        println!("{:#?}", out.last().unwrap());
                    } else if self.mode == Mode::Rep {
                        out.push(Line {
                            label: label_vec,
                            statement: Statement::Rep,
                        });
                        println!("{:#?}", out.last().unwrap());
                    }

                    self.mode = Mode::None;
                    self.symbol = String::new();

                    operand_vec = Vec::new();
                    label_vec = Vec::new();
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
