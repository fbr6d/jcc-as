use crate::expression::*;
use crate::lexer::*;
use crate::names::*;

#[derive(Debug, PartialEq)]
pub struct Line {
    pub state: LineState,

    pub label: Vec<Label>,

    pub statement: StatementType,
}

#[derive(Debug, PartialEq)]
pub enum LineState {
    None,
    Label,
    Instruction,
    Directive,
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

    pub fn handle_expr(&mut self) -> Box<Expression> {
        self.advance(1);
        let mut expression = Expression {
            unary: self.handle_unary(),
            expr_vec: Vec::new(),
        };

        while let Some(token) = self.peek(0) {
            let tokentype = &token.token_type;
            let line = token.line;
            let col = token.col;

            let push = match tokentype {
                TokenType::Plus => {
                    self.advance(1);
                    ('+', self.handle_unary())
                }
                TokenType::Minus => {
                    self.advance(1);
                    ('-', self.handle_unary())
                }
                _ => break,
            };
            expression.expr_vec.push(push);
        }

        self.advance(1);

        Box::new(expression)
    }

    pub fn handle_atom(&mut self) -> Box<Atom> {
        Box::new(
            match self
                .peek(0)
                .unwrap()
                .token_type
            {
                TokenType::Int(int) => {
                    self.advance(1);
                    Atom::Int(int)
                }
                TokenType::Char(char) => {
                    self.advance(1);
                    Atom::Char(char)
                }
                TokenType::Name(ref name) => {
                    let copy = Atom::Symbol(name.clone());
                    self.advance(1);
                    copy
                }
                TokenType::LeftParent => Atom::Expression(self.handle_expr()),
                _ => Atom::None,
            },
        )
    }

    pub fn handle_unary(&mut self) -> Box<Unary> {
        let mut unary = Unary {
            sign: Sign::None,
            atom: Box::new(Atom::None),
        };

        let atom = match self
            .peek(0)
            .unwrap()
            .token_type
        {
            TokenType::Plus => {
                unary.sign = Sign::Positive;
                self.advance(1);
                self.handle_atom()
            }
            TokenType::Minus => {
                unary.sign = Sign::Negative;
                self.advance(1);
                self.handle_atom()
            }
            _ => self.handle_atom(),
        };

        *unary.atom = *atom;

        Box::new(unary)
    }

    pub fn handle_address_expr(&mut self) -> Box<AddressExpr> {
        let mut addres_expr = AddressExpr {
            unary: Box::new(Unary {
                sign: Sign::None,
                atom: Box::new(Atom::None),
            }),
            reloc_suffix: RelocsuffixType::None,
            address_expr_vec: Vec::new(),
        };

        addres_expr.unary = self.handle_unary();

        while let Some(token) = self.peek(0) {
            let tokentype = &token.token_type;
            let line = token.line;
            let col = token.col;

            let push = match tokentype {
                TokenType::Plus => {
                    self.advance(1);
                    ('+', self.handle_unary())
                }
                TokenType::Minus => {
                    self.advance(1);
                    ('-', self.handle_unary())
                }
                _ => break,
            };
            addres_expr
                .address_expr_vec
                .push(push);
        }

        Box::new(addres_expr)
    }

    pub fn get_operand_list(&mut self) -> Vec<OperandType> {
        let mut out = Vec::new();
        while let Some(token) = self.peek(0) {
            let tokentype = &token.token_type;
            let line = token.line;
            let col = token.col;

            match tokentype {
                TokenType::Register(reg) => {
                    out.push(OperandType::Register(RegisterName::from(reg)));
                    self.advance(1);
                }

                TokenType::OffsetFlat => {
                    self.advance(1);
                    let address_expr = self.handle_address_expr();
                    let immediate = Immediate {
                        offsetflat: true,
                        address_expr,
                    };
                    out.push(OperandType::Immediate(immediate));
                }
                TokenType::Int(_int) => {
                    let address_expr = self.handle_address_expr();
                    let immediate = Immediate {
                        offsetflat: false,
                        address_expr,
                    };
                    out.push(OperandType::Immediate(immediate));
                }
                TokenType::Plus | TokenType::Minus => {
                    let address_expr = self.handle_address_expr();
                    let immediate = Immediate {
                        offsetflat: false,
                        address_expr,
                    };
                    out.push(OperandType::Immediate(immediate));
                }

                TokenType::Byte
                | TokenType::Word
                | TokenType::DWord
                | TokenType::QWord
                | TokenType::XmmWord
                | TokenType::TByte => {}

                TokenType::Comma => {
                    self.advance(1);
                }
                _ => break,
            }
        }

        out
    }

    pub fn parse(&mut self) -> Vec<Line> {
        let mut out = Vec::new();
        let mut current_line = Line {
            state: LineState::None,
            label: Vec::new(),
            statement: StatementType::None,
        };
        while let Some(token) = self.peek(0) {
            let tokentype = &token.token_type;
            let line = token.line;
            let col = token.col;

            match tokentype {
                TokenType::Label(label) => {
                    if current_line.state == LineState::None
                        && current_line.state == LineState::Label
                    {
                        current_line.state = LineState::Label;

                        current_line
                            .label
                            .push(Label {
                                name: label.to_string(),
                            });
                    } else {
                        panic!();
                    }
                }

                TokenType::Directive(dir) => {
                    if current_line.state != LineState::Instruction {
                        current_line.state = LineState::Directive;
                    } else {
                        panic!();
                    }
                }

                TokenType::Mnemonic(mne) => {
                    if current_line.state != LineState::Directive {
                        current_line.state = LineState::Instruction;

                        let mnemonic_name = MnemonicName::from(mne);
                        self.advance(1);
                        let operand_list = self.get_operand_list();

                        current_line.statement = StatementType::Instruction(Instruction {
                            mnemonic: mnemonic_name,
                            operand_list,
                        })
                    } else {
                        panic!()
                    }
                }

                TokenType::LE => {
                    out.push(current_line);
                    current_line = Line {
                        state: LineState::None,
                        label: Vec::new(),
                        statement: StatementType::None,
                    };
                    self.advance(1);
                }

                _ => panic!(),
            }
        }

        out
    }
}
