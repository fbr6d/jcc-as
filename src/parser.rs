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
    address_expr: AddressExpr,
}

#[derive(Debug, PartialEq)]
pub struct AddressExpr {
    unary: Unary,
    reloc_suffix: RelocsuffixType,
    address_expr_vec: Vec<(char, Unary)>,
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

    pub fn handle_expr(&mut self) -> Expression {
        let mut expression = Expression {
            unary: self.handle_unary(),
            expr_vec: Vec::new(),
        };

        while let Some(token) = self.peek(0) {
            let tokentype = &token.token_type;
            let line = token.line;
            let col = token.col;

            let push = match tokentype {
                TokenType::Plus => ('+', self.handle_unary()),
                TokenType::Minus => ('-', self.handle_unary()),
                _ => panic!(),
            };
            expression.expr_vec.push(push);
        }

        expression
    }

    pub fn handle_atom(&mut self) -> Atom {
        match &self
            .peek(0)
            .unwrap()
            .token_type
        {
            TokenType::Int(int) => Atom::Int(*int),
            TokenType::Char(char) => Atom::Char(*char),
            TokenType::Name(name) => Atom::Symbol(name.clone()),
            TokenType::LeftParent => Atom::Expression(self.handle_expr()),
            _ => panic!(),
        }
    }

    pub fn handle_unary(&mut self) -> Unary {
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

        *unary.atom = atom;

        unary
    }

    pub fn handle_address_expr(&mut self) -> AddressExpr {
        let mut addres_expr = AddressExpr {
            unary: Unary {
                sign: Sign::None,
                atom: Box::new(Atom::None),
            },
            reloc_suffix: RelocsuffixType::None,
            address_expr_vec: Vec::new(),
        };

        let unary = self.handle_unary();

        addres_expr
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
                }
                TokenType::OffsetFlat => {
                    self.advance(1);
                    let address_expr = self.handle_address_expr();
                    let mut immediate = Immediate {
                        offsetflat: true,
                        address_expr,
                    };
                }

                TokenType::Comma => {
                    self.advance(1);
                }
                _ => panic!(),
            }
        }

        out
    }

    pub fn parse(&mut self) {
        while let Some(token) = self.peek(0) {
            let mut current_line = Line {
                state: LineState::None,
                label: Vec::new(),
                statement: StatementType::None,
            };

            let tokentype = &token.token_type;
            let line = token.line;
            let col = token.col;

            match tokentype {
                TokenType::Label(label) => {
                    if current_line.state == LineState::None {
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
                    } else {
                        panic!()
                    }
                }

                _ => panic!(),
            }
        }
    }
}
