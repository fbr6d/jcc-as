use crate::error;
use crate::token::*;
use std::collections::VecDeque;

#[derive(Debug, PartialEq)]
pub struct Line {
    pub label: Vec<ParsedLabel>,
    pub statement: Option<Statement>,
}

#[derive(Debug, PartialEq)]
pub struct ParsedLabel {
    pub symbol: String,
}

#[derive(Debug, PartialEq)]
pub enum Statement {
    Instruction(Instruction),
    Directive(Directive),
    Rep,
}

#[derive(Debug, PartialEq)]
pub struct Instruction {
    pub mnemonic: Mnemonic,
    pub operand_list: Option<Vec<Operand>>,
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
pub struct Expect {
    strength: ExpectStrength,
    e_type: ExpectType,
    parsing: Parsing,
}

#[derive(Debug, PartialEq)]
pub enum ExpectStrength {
    Strong,
    Weak,
}

#[derive(Debug, PartialEq)]
pub enum ExpectType {
    WS,
    LE,

    Comma,        // ,
    Colon,        // :
    At,           // @
    Asterisk,     // *
    Hash,         // #
    Plus,         // +
    Minus,        // -
    Percent,      // %
    BracketOpen,  // [
    BracketClose, // ]
    ParentOpen,   // (
    ParentClose,  // )

    Movsb,

    LineStart,
    Label,
    Instruction,
    Directive,
    Comment,
}

#[derive(Debug, PartialEq)]
pub enum Parsing {
    Line,
    Label,
    Instruction,
    Directive,
    Comment,
}

#[derive(Debug, PartialEq)]
pub struct Parser {
    pub tokens: Vec<Token>,
    pub line: Vec<Line>,
    pub line_candidate: Line,
    pub index: usize,
    pub expect: VecDeque<Expect>,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            line: Vec::new(),
            index: 0,
            line_candidate: Line {
                label: Vec::new(),
                statement: None,
            },
            expect: VecDeque::new(),
        }
    }

    pub fn peek(&self) -> Token {
        self.tokens[self.index].clone()
    }

    pub fn consume(&mut self) -> Token {
        let out = self.peek();
        self.index += 1;
        out
    }

    pub fn consume_throw(&mut self) {
        self.index += 1;
    }

    pub fn pop_expect(&mut self) -> (ExpectStrength, ExpectType, Parsing) {
        let Expect {
            strength,
            e_type,
            parsing,
        } = self
            .expect
            .pop_front()
            .unwrap();
        (strength, e_type, parsing)
    }
    pub fn push_expect(&mut self, strength: ExpectStrength, e_type: ExpectType, parsing: Parsing) {
        self.expect.push_back(Expect {
            strength,
            e_type,
            parsing,
        });
    }

    pub fn expect(&mut self) {
        println!("{:#?}", self.line_candidate);

        match self.pop_expect() {
            (ExpectStrength::Strong, ExpectType::LineStart, Parsing::Line) => {
                match self.peek().t_type {
                    // Label
                    TokenType::Name(name) => {
                        self.consume();
                        self.push_expect(ExpectStrength::Strong, ExpectType::Colon, Parsing::Label);
                        self.expect();
                    }
                    TokenType::Quote(quote) => {
                        self.consume();
                        self.push_expect(ExpectStrength::Strong, ExpectType::Colon, Parsing::Label);
                        self.expect();
                    }

                    //Statement : Instruction
                    TokenType::Mnemonic(mnemonic) => self.consume_throw(),
                    TokenType::Rep => self.consume_throw(),

                    //Statement : Directive
                    TokenType::Directive(directive) => self.consume_throw(),
                    TokenType::IntelSyntax => {
                        self.consume();
                        self.push_expect(
                            ExpectStrength::Strong,
                            ExpectType::WS,
                            Parsing::Directive,
                        );
                    }

                    TokenType::Hash => self.consume_throw(),

                    _ => panic!(),
                }
            }
            (ExpectStrength::Strong, ExpectType::Colon, Parsing::Label) => {
                let tok = self.consume();
                let mut symbol = String::new();

                if let TokenType::Name(name) = tok.t_type {
                    symbol = name;
                } else if let TokenType::Quote(quote) = tok.t_type {
                    symbol = quote;
                }

                self.line_candidate
                    .label
                    .push(ParsedLabel { symbol });
                self.push_expect(ExpectStrength::Weak, ExpectType::Label, Parsing::Label);
                self.expect();
            }

            _ => panic!(),
        }
    }

    pub fn parse(&mut self) -> Vec<Line> {
        let mut out = Vec::new();
        let mut statement: Option<Statement> = None;

        while self.peek().t_type == TokenType::WhiteSpace
            || self.peek().t_type == TokenType::LineEnd
        {
            self.consume();
        }

        self.push_expect(ExpectStrength::Strong, ExpectType::LineStart, Parsing::Line);
        self.expect();

        out
    }
}
