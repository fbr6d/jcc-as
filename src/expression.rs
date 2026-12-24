use crate::{lexer::TokenType, parser::*};

#[derive(Debug, PartialEq)]
pub struct Unary {
    pub sign: Sign,
    pub atom: Box<Atom>,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Sign {
    None,
    Positive,
    Negative,
}

#[derive(Debug, PartialEq)]
pub enum Atom {
    None,
    Int(u64),
    Char(char),
    Symbol(String),
    Expression(Box<Expression>),
}

#[derive(Debug, PartialEq)]
pub struct Expression {
    pub unary: Box<Unary>,
    pub expr_vec: Vec<(char, Box<Unary>)>,
}

#[derive(Debug, PartialEq)]
pub struct AddressExpr {
    pub unary: Box<Unary>,
    pub reloc_suffix: RelocsuffixType,
    pub address_expr_vec: Vec<(char, Box<Unary>)>,
}
