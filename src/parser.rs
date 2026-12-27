use core::panic;

use crate::error;
use crate::expression;
use crate::expression::*;
use crate::lexer::*;
use crate::names::*;
use crate::tokenizer::Float;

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
    pub rep: bool,
    pub mnemonic: MnemonicName,
    pub operand_list: Vec<OperandType>,
}

#[derive(Debug, PartialEq)]
pub struct Directive {
    directive: DirectiveName,
    directive_type: DirectiveType,
}

#[derive(Debug, PartialEq)]
pub enum DirectiveType {
    NoArgument,
    Data(Vec<Box<Expression>>),
    Symbol(Vec<String>),
    String(Vec<String>),
    Float(Vec<(Sign, Number)>),
    IntelSyntax,
    Section(Section),
    Type(String, Type),
    Size(String, Expression),
    Set(String, Expression),
    Comm(String, Expression, Option<Expression>),
    Align(Expression, Option<Expression>, Option<Expression>),
}

#[derive(Debug, PartialEq)]
pub enum Number {
    Int(u64),
    Float(Float),
}

#[derive(Debug, PartialEq)]
pub struct Type {
    symbol: char,
    name: String,
}

#[derive(Debug, PartialEq)]
pub struct Section {
    symbol: String,
    name_vec: Vec<String>,
    string: Option<String>,
    type_: Option<Type>,
    expression: Option<Expression>,
}

#[derive(Debug, PartialEq)]
pub enum OperandType {
    Register(RegisterName),
    Immediate(Immediate),
    Memory(Memory),
}

#[derive(Debug, PartialEq)]
pub struct Immediate {
    offsetflat: bool,
    address_expr: Box<AddressExpr>,
}

#[derive(Debug, PartialEq)]
pub struct Memory {
    pub size: Size,
    pub fs: bool,
    pub adress_type: MemoryAddrType,
}

#[derive(Debug, PartialEq)]
pub enum Size {
    None,
    Byte,
    Word,
    DWord,
    QWord,
    XMMWord,
    TByte,
}

#[derive(Debug, PartialEq)]
pub enum MemoryAddrType {
    None,
    BracketAddress(BracketAddress),
    Displacement(Displacement),
}

#[derive(Debug, PartialEq)]
pub struct BracketAddress {
    address_sum: AddressSum,
}

#[derive(Debug, PartialEq)]
pub struct Displacement {
    unary: Box<Unary>,
    reloc_suffix_type: RelocsuffixType,
    bracket_address: Option<BracketAddress>,
}

#[derive(Debug, PartialEq)]
pub struct AddressSum {
    address_term: AddressTerm,
    term_vec: Vec<(Sign, AddressTerm)>,
}

#[derive(Debug, PartialEq)]
pub enum AddressTerm {
    None,
    Base(RegisterName),
    Index(RegisterName, u64),
    Rip,
    Displacement(Box<Unary>, RelocsuffixType),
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
    pub parent_vec: Vec<char>,
}

impl Parser {
    pub fn from(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            index: 0,
            parent_vec: Vec::new(),
        }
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

    fn cur(&self) -> &Token {
        self.peek(0)
            .expect("parser: can't peek token")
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

    pub fn handle_expr(&mut self) -> Box<Expression> {
        let mut out = Vec::new();
        let unary = self.handle_unary();

        while let Some(token) = self.peek(0) {
            let line = token.line;
            let col = token.col;
            match &token.token_type {
                TokenType::Plus => {
                    self.advance(1);
                    out.push((Sign::Positive, self.handle_unary()));
                }
                TokenType::Minus => {
                    self.advance(1);
                    out.push((Sign::Negative, self.handle_unary()));
                }
                TokenType::RightParent => {
                    if let Some(chr) = self.parent_vec.pop() {
                        if chr == '(' {
                            self.advance(1);
                            break;
                        } else {
                            error(line, col, "unmatched ')'");
                        }
                    } else {
                        error(line, col, "unmatched ')'");
                    }
                }
                TokenType::Comma | TokenType::LE => break,

                _ => error(token.line, token.col, "unexpected token in expression"),
            }
        }

        Box::new(Expression {
            unary,
            expr_vec: out,
        })
    }

    pub fn handle_atom(&mut self) -> Box<Atom> {
        let Some(token) = self.peek(0) else { panic!() };

        match &token.token_type {
            TokenType::Int(int) => {
                let int = *int;
                self.advance(1);
                Box::new(Atom::Int(int))
            }
            TokenType::Char(char) => {
                let char = *char;
                self.advance(1);
                Box::new(Atom::Char(char))
            }
            TokenType::Name(name) => {
                let name = name.to_string();
                self.advance(1);
                Box::new(Atom::Symbol(name.to_string()))
            }
            TokenType::String(name) => {
                let name = name.to_string();
                self.advance(1);
                Box::new(Atom::Symbol(name.to_string()))
            }
            TokenType::LeftParent => {
                self.parent_vec.push('(');
                self.advance(1);
                let expr = self.handle_expr();
                if let Some(token) = self.peek(-1)
                    && matches!(token.token_type, TokenType::RightParent)
                {
                } else {
                    error(self.cur().line, self.cur().col, "missing ')'")
                };
                Box::new(Atom::Expression(expr))
            }
            _ => error(token.line, token.col, "expected number, symbol or '(' in expression"),
        }
    }

    pub fn handle_unary(&mut self) -> Box<Unary> {
        let mut unary = Unary {
            sign: Sign::None,
            atom: Box::new(Atom::None),
        };

        if let Some(token) = self.peek(0) {
            let line = token.line;
            let col = token.col;
            match &token.token_type {
                TokenType::Plus => {
                    unary.sign = Sign::Positive;
                    self.advance(1);
                    unary.atom = self.handle_atom();
                    if matches!(*unary.atom, Atom::None) {
                        error(line, col, "missing value after '+'");
                    }
                }
                TokenType::Minus => {
                    unary.sign = Sign::Negative;
                    self.advance(1);
                    unary.atom = self.handle_atom();
                    if matches!(*unary.atom, Atom::None) {
                        error(line, col, "missing value after '-'");
                    }
                }
                _ => {
                    unary.atom = self.handle_atom();
                    if matches!(*unary.atom, Atom::None) {
                        error(line, col, "missing value in expression");
                    }
                }
            }
        }

        Box::new(unary)
    }

    pub fn handle_address_expr(&mut self) -> Box<AddressExpr> {
        let mut out = Vec::new();
        let unary = self.handle_unary();

        let Some(token) = self.peek(0) else { panic!() };

        let reloc_suffix = match &token.token_type {
            TokenType::Plt => {
                self.advance(1);
                RelocsuffixType::Plt
            }
            TokenType::Gotpcrel => {
                self.advance(1);
                RelocsuffixType::Gotpcrel
            }
            TokenType::Tpoff => {
                self.advance(1);
                RelocsuffixType::Tpoff
            }
            TokenType::Gottpoff => {
                self.advance(1);
                RelocsuffixType::Gottpoff
            }
            _ => RelocsuffixType::None,
        };

        while let Some(token) = self.peek(0) {
            let line = token.line;
            let col = token.col;
            match &token.token_type {
                TokenType::Plus => {
                    self.advance(1);
                    out.push((Sign::Positive, self.handle_unary()));
                }
                TokenType::Minus => {
                    self.advance(1);
                    out.push((Sign::Negative, self.handle_unary()));
                }
                TokenType::RightParent => {
                    if let Some(chr) = self.parent_vec.pop() {
                        if chr == '(' {
                            self.advance(1);
                            break;
                        } else {
                            error(line, col, "unmatched ')'");
                        }
                    } else {
                        error(line, col, "unmatched ')'");
                    }
                }

                _ => break,
            }
        }

        Box::new(AddressExpr {
            unary,
            reloc_suffix,
            address_expr_vec: out,
        })
    }

    pub fn handle_memory_addr_type(&mut self) -> MemoryAddrType {
        let Some(token) = self.peek(0) else { panic!() };

        match token.token_type {
            // bracket address
            TokenType::LeftBracket => {
                self.advance(1);
                MemoryAddrType::BracketAddress(self.handle_bracket_address())
            }

            // displacement
            TokenType::Plus
            | TokenType::Minus
            | TokenType::Int(_)
            | TokenType::Char(_)
            | TokenType::Name(_)
            | TokenType::String(_)
            | TokenType::LeftParent => {
                let line = token.line;
                let col = token.col;
                if matches!(token.token_type, TokenType::LeftParent) {
                    self.parent_vec.push('(');
                }
                let unary = self.handle_unary();
                let reloc_suffix_type = if let Some(token) = self.peek(0)
                    && matches!(
                        token.token_type,
                        TokenType::Plt
                            | TokenType::Gotpcrel
                            | TokenType::Tpoff
                            | TokenType::Gottpoff
                    ) {
                    match &token.token_type {
                        TokenType::Plt => {
                            self.advance(1);
                            RelocsuffixType::Plt
                        }
                        TokenType::Gotpcrel => {
                            self.advance(1);
                            RelocsuffixType::Gotpcrel
                        }
                        TokenType::Tpoff => {
                            self.advance(1);
                            RelocsuffixType::Tpoff
                        }
                        TokenType::Gottpoff => {
                            self.advance(1);
                            RelocsuffixType::Gottpoff
                        }
                        _ => RelocsuffixType::None,
                    }
                } else {
                    RelocsuffixType::None
                };
                let bracket_address = if let Some(token) = self.peek(0)
                    && matches!(token.token_type, TokenType::LeftBracket)
                {
                    self.advance(1);
                    Some(self.handle_bracket_address())
                } else {
                    None
                };

                MemoryAddrType::Displacement(Displacement {
                    unary,
                    reloc_suffix_type,
                    bracket_address,
                })
            }

            _ => MemoryAddrType::None,
        }
    }

    pub fn handle_bracket_address(&mut self) -> BracketAddress {
        let address_term = self.handle_address_term();
        let mut term_vec = Vec::new();
        let mut right_bracket = false;
        let mut line = 0;
        let mut col = 0;

        while let Some(token) = self.peek(0) {
            line = token.line;
            col = token.col;
            match &token.token_type {
                TokenType::Plus => {
                    self.advance(1);
                    term_vec.push((Sign::Positive, self.handle_address_term()))
                }
                TokenType::Minus => {
                    self.advance(1);
                    term_vec.push((Sign::Negative, self.handle_address_term()))
                }
                TokenType::RightBracket => {
                    right_bracket = true;
                    self.advance(1);
                    break;
                }

                _ => break,
            }
        }

        if let Some(token) = self.peek(0)
            && !matches!(token.token_type, TokenType::LE | TokenType::Comma)
        {
            error(line, col, "unexpected token in memory operand")
        }

        if !right_bracket {
            error(line, col, "missing ']'")
        }

        BracketAddress {
            address_sum: AddressSum {
                address_term,
                term_vec,
            },
        }
    }

    pub fn handle_address_term(&mut self) -> AddressTerm {
        let token = self.peek(0).unwrap();

        match &token.token_type {
            TokenType::Register(reg) => {
                if let Some(token) = self.peek(1)
                    && matches!(token.token_type, TokenType::Mul)
                {
                    if let Some(token) = self.peek(2)
                        && let TokenType::Int(int) = token.token_type
                    {
                        if !(reg.eq("rax")
                            || reg.eq("rcx")
                            || reg.eq("rdx")
                            || reg.eq("rbx")
                            || reg.eq("rbp")
                            || reg.eq("rsi")
                            || reg.eq("rdi")
                            || reg.eq("r8")
                            || reg.eq("r9")
                            || reg.eq("r10")
                            || reg.eq("r11")
                            || reg.eq("r12")
                            || reg.eq("r13")
                            || reg.eq("r14")
                            || reg.eq("r15"))
                            || !(int == 1 || int == 2 || int == 4 || int == 8)
                        {
                            error(token.line, token.col, "invalid index register or scale factor (scale must be 1, 2, 4 or 8)");
                        }
                        let out = AddressTerm::Index(RegisterName::from(reg), int);
                        self.advance(3);
                        out
                    } else {
                        error(token.line, token.col, "expected scale factor after '*'")
                    }
                } else {
                    let out = AddressTerm::Base(RegisterName::from(reg));
                    self.advance(1);
                    out
                }
            }

            TokenType::Name(name) if name.eq("rip") => {
                self.advance(1);
                AddressTerm::Rip
            }

            TokenType::Plus
            | TokenType::Minus
            | TokenType::Int(_)
            | TokenType::Char(_)
            | TokenType::Name(_)
            | TokenType::String(_)
            | TokenType::LeftParent => {
                let line = token.line;
                let col = token.col;
                if matches!(token.token_type, TokenType::LeftParent) {
                    self.parent_vec.push('(');
                }
                let unary = self.handle_unary();
                let reloc_suffix_type = if let Some(token) = self.peek(0) {
                    match token.token_type {
                        TokenType::Plt => {
                            self.advance(1);
                            RelocsuffixType::Plt
                        }
                        TokenType::Gotpcrel => {
                            self.advance(1);
                            RelocsuffixType::Gotpcrel
                        }
                        TokenType::Tpoff => {
                            self.advance(1);
                            RelocsuffixType::Tpoff
                        }
                        TokenType::Gottpoff => {
                            self.advance(1);
                            RelocsuffixType::Gottpoff
                        }
                        _ => RelocsuffixType::None,
                    }
                } else {
                    error(line, col, "unexpected end of input in memory operand")
                };
                AddressTerm::Displacement(unary, reloc_suffix_type)
            }

            _ => error(token.line, token.col, "expected register or displacement in memory operand"),
        }
    }

    pub fn handle_fs(&mut self) -> bool {
        if let Some(token) = self.peek(0)
            && matches!(token.token_type, TokenType::Fs)
        {
            self.advance(1);
            true
        } else {
            false
        }
    }

    pub fn handle_memory(&mut self) -> Memory {
        let mut memory = Memory {
            size: Size::None,
            fs: false,
            adress_type: MemoryAddrType::None,
        };

        while let Some(token) = self.peek(0) {
            let line = token.line;
            let col = token.col;
            match token.token_type {
                TokenType::Byte => {
                    memory.size = Size::Byte;
                    self.advance(1);
                    memory.fs = self.handle_fs();
                    memory.adress_type = self.handle_memory_addr_type();
                    if let Some(token) = self.peek(0)
                        && matches!(token.token_type, TokenType::LE | TokenType::Comma)
                    {
                    } else {
                        error(line, col, "expected ',' or end of line after memory operand");
                    };
                }
                TokenType::Word => {
                    memory.size = Size::Word;
                    self.advance(1);
                    memory.fs = self.handle_fs();
                    memory.adress_type = self.handle_memory_addr_type();
                    if let Some(token) = self.peek(0)
                        && matches!(token.token_type, TokenType::LE | TokenType::Comma)
                    {
                    } else {
                        error(line, col, "expected ',' or end of line after memory operand");
                    };
                }
                TokenType::DWord => {
                    memory.size = Size::DWord;
                    self.advance(1);
                    memory.fs = self.handle_fs();
                    memory.adress_type = self.handle_memory_addr_type();
                    if let Some(token) = self.peek(0)
                        && matches!(token.token_type, TokenType::LE | TokenType::Comma)
                    {
                    } else {
                        error(line, col, "expected ',' or end of line after memory operand");
                    };
                }
                TokenType::QWord => {
                    memory.size = Size::QWord;
                    self.advance(1);
                    memory.fs = self.handle_fs();
                    memory.adress_type = self.handle_memory_addr_type();
                    if let Some(token) = self.peek(0)
                        && matches!(token.token_type, TokenType::LE | TokenType::Comma)
                    {
                    } else {
                        error(line, col, "expected ',' or end of line after memory operand");
                    };
                }
                TokenType::XmmWord => {
                    memory.size = Size::XMMWord;
                    self.advance(1);
                    memory.fs = self.handle_fs();
                    memory.adress_type = self.handle_memory_addr_type();
                    if let Some(token) = self.peek(0)
                        && matches!(token.token_type, TokenType::LE | TokenType::Comma)
                    {
                    } else {
                        error(line, col, "expected ',' or end of line after memory operand");
                    };
                }
                TokenType::TByte => {
                    memory.size = Size::TByte;
                    self.advance(1);
                    memory.fs = self.handle_fs();
                    memory.adress_type = self.handle_memory_addr_type();
                    if let Some(token) = self.peek(0)
                        && matches!(token.token_type, TokenType::LE | TokenType::Comma)
                    {
                    } else {
                        error(line, col, "expected ',' or end of line after memory operand");
                    };
                }

                TokenType::Fs => {
                    memory.fs = true;
                    self.advance(1);
                    memory.adress_type = self.handle_memory_addr_type();
                    if let Some(token) = self.peek(0)
                        && matches!(token.token_type, TokenType::LE | TokenType::Comma)
                    {
                    } else {
                        error(line, col, "expected ',' or end of line after memory operand");
                    };
                }

                TokenType::Plus
                | TokenType::Minus
                | TokenType::Int(_)
                | TokenType::Char(_)
                | TokenType::Name(_)
                | TokenType::String(_)
                | TokenType::LeftParent => {
                    if matches!(token.token_type, TokenType::LeftParent) {
                        self.parent_vec.push('(');
                    }
                    memory.adress_type = self.handle_memory_addr_type();
                    if let Some(token) = self.peek(0)
                        && matches!(token.token_type, TokenType::LE | TokenType::Comma)
                    {
                    } else {
                        error(line, col, "expected ',' or end of line after memory operand");
                    };
                }

                TokenType::LeftBracket => {
                    memory.adress_type = self.handle_memory_addr_type();
                    if let Some(token) = self.peek(0)
                        && matches!(token.token_type, TokenType::LE | TokenType::Comma)
                    {
                    } else {
                        error(line, col, "expected ',' or end of line after memory operand");
                    };
                }
                TokenType::LE => break,
                TokenType::Comma => break,

                _ => error(
                    token.line,
                    token.col,
                    "unexpected token in memory operand",
                ),
            }
        }

        memory
    }
    pub fn is_next_exist_and_no_comma(&self) -> bool {
        if let Some(token) = self.peek(-1)
            && !matches!(token.token_type, TokenType::Comma)
            && self.is_next_exist()
        {
            true
        } else {
            false
        }
    }

    pub fn is_next_exist(&self) -> bool {
        if let Some(token) = self.peek(0) {
            matches!(
                token.token_type,
                TokenType::Register(_)
                    | TokenType::OffsetFlat
                    | TokenType::Plus
                    | TokenType::Minus
                    | TokenType::Int(_)
                    | TokenType::Char(_)
                    | TokenType::Name(_)
                    | TokenType::String(_)
                    | TokenType::LeftParent
                    | TokenType::Byte
                    | TokenType::Word
                    | TokenType::DWord
                    | TokenType::QWord
                    | TokenType::XmmWord
                    | TokenType::TByte
                    | TokenType::Fs
                    | TokenType::LeftBracket
            )
        } else {
            false
        }
    }

    pub fn handle_operand_list(&mut self) -> Vec<OperandType> {
        let mut out = Vec::new();

        'out: while let Some(token) = self.peek(0) {
            let line = token.line;
            let col = token.col;
            match &token.token_type {
                // Register
                TokenType::Register(reg) => {
                    let register = reg.clone();
                    self.advance(1);
                    out.push(OperandType::Register(RegisterName::from(&register[..])));
                    if self.is_next_exist_and_no_comma() {
                        error(line, col, "expected ',' between operands")
                    }
                }

                // Immediate
                TokenType::OffsetFlat => {
                    self.advance(1);
                    out.push(OperandType::Immediate(Immediate {
                        offsetflat: true,
                        address_expr: self.handle_address_expr(),
                    }));
                    if self.is_next_exist_and_no_comma() {
                        error(line, col, "expected ',' between operands")
                    }
                }
                TokenType::Plus
                | TokenType::Minus
                | TokenType::Int(_)
                | TokenType::Char(_)
                | TokenType::Name(_)
                | TokenType::String(_)
                | TokenType::LeftParent => {
                    if matches!(token.token_type, TokenType::LeftParent) {
                        self.parent_vec.push('(');
                    }
                    let mut index = 0;
                    // check memory
                    while let Some(token) = self.peek(index) {
                        let line = token.line;
                        let col = token.col;
                        match &token.token_type {
                            TokenType::Byte
                            | TokenType::Word
                            | TokenType::DWord
                            | TokenType::QWord
                            | TokenType::XmmWord
                            | TokenType::TByte
                            | TokenType::Fs
                            | TokenType::LeftBracket => {
                                let memory = self.handle_memory();
                                match &memory.adress_type {
                                    MemoryAddrType::None => {
                                        error(line, col, "expected memory address")
                                    }
                                    MemoryAddrType::BracketAddress(br) => {
                                        if br.address_sum.address_term == AddressTerm::None
                                            && br
                                                .address_sum
                                                .term_vec
                                                .is_empty()
                                        {
                                            error(line, col, "empty memory operand '[]'")
                                        }
                                        for (_, term) in &br.address_sum.term_vec {
                                            if *term == AddressTerm::None {
                                                error(line, col, "missing term after '+' or '-' in memory operand")
                                            }
                                        }
                                    }
                                    MemoryAddrType::Displacement(dis) => {
                                        if *dis.unary.atom == Atom::None {
                                            error(line, col, "missing displacement in memory operand")
                                        }
                                    }
                                }
                                out.push(OperandType::Memory(memory));
                                if self.is_next_exist_and_no_comma() {
                                    error(line, col, "expected ',' between operands")
                                }
                                continue 'out;
                            }
                            _ => (),
                        }
                        index += 1;
                    }

                    out.push(OperandType::Immediate(Immediate {
                        offsetflat: false,
                        address_expr: self.handle_address_expr(),
                    }));
                    if self.is_next_exist_and_no_comma() {
                        error(line, col, "expected ',' between operands")
                    }
                }

                // Memory
                TokenType::Byte
                | TokenType::Word
                | TokenType::DWord
                | TokenType::QWord
                | TokenType::XmmWord
                | TokenType::TByte
                | TokenType::Fs
                | TokenType::LeftBracket => {
                    let memory = self.handle_memory();
                    match &memory.adress_type {
                        MemoryAddrType::None => {
                            error(line, col, "expected memory address")
                        }
                        MemoryAddrType::BracketAddress(br) => {
                            if br.address_sum.address_term == AddressTerm::None
                                && br
                                    .address_sum
                                    .term_vec
                                    .is_empty()
                            {
                                error(line, col, "empty memory operand '[]'")
                            }
                            for (_, term) in &br.address_sum.term_vec {
                                if *term == AddressTerm::None {
                                    error(line, col, "missing term after '+' or '-' in memory operand")
                                }
                            }
                        }
                        MemoryAddrType::Displacement(dis) => {
                            if *dis.unary.atom == Atom::None {
                                error(line, col, "missing displacement in memory operand")
                            }
                        }
                    }
                    out.push(OperandType::Memory(memory));
                    if self.is_next_exist_and_no_comma() {
                        error(line, col, "expected ',' between operands")
                    }
                }

                TokenType::Comma => {
                    if let Some(token) = self.peek(-1)
                        && !matches!(
                            token.token_type,
                            TokenType::Register(_)
                                | TokenType::OffsetFlat
                                | TokenType::Plus
                                | TokenType::Minus
                                | TokenType::Int(_)
                                | TokenType::Char(_)
                                | TokenType::Name(_)
                                | TokenType::String(_)
                                | TokenType::LeftParent
                                | TokenType::Byte
                                | TokenType::Word
                                | TokenType::DWord
                                | TokenType::QWord
                                | TokenType::XmmWord
                                | TokenType::TByte
                                | TokenType::Fs
                                | TokenType::LeftBracket
                                | TokenType::RightBracket
                                | TokenType::Tpoff
                                | TokenType::Gotpcrel
                                | TokenType::Plt
                                | TokenType::Gottpoff
                        )
                    {
                        println!("{:?}", token);
                        error(token.line, token.col, "expected operand before ','")
                    }
                    if let Some(token) = self.peek(1)
                        && !matches!(
                            token.token_type,
                            TokenType::Register(_)
                                | TokenType::OffsetFlat
                                | TokenType::Plus
                                | TokenType::Minus
                                | TokenType::Int(_)
                                | TokenType::Char(_)
                                | TokenType::Name(_)
                                | TokenType::String(_)
                                | TokenType::LeftParent
                                | TokenType::Byte
                                | TokenType::Word
                                | TokenType::DWord
                                | TokenType::QWord
                                | TokenType::XmmWord
                                | TokenType::TByte
                                | TokenType::Fs
                                | TokenType::LeftBracket
                        )
                    {
                        println!("{:?}", token);
                        error(token.line, token.col, "expected operand after ','")
                    }
                    self.advance(1);
                }
                _ => break,
            }
        }

        out
    }

    pub fn handle_instruction(&mut self) -> Instruction {
        let Some(token) = self.peek(0) else {
            panic!();
        };

        if token.token_type == TokenType::Rep {
            self.advance(1);
            return Instruction {
                rep: true,
                mnemonic: MnemonicName::Movsb,
                operand_list: Vec::new(),
            };
        }

        let TokenType::Mnemonic(mne) = &token.token_type else {
            error(token.line, token.col, "expected instruction mnemonic")
        };
        let mnemonic = MnemonicName::from(mne);

        self.advance(1);

        let operand_list = self.handle_operand_list();

        Instruction {
            rep: false,
            mnemonic,
            operand_list,
        }
    }

    pub fn handle_expr_list(&mut self) -> Vec<Box<Expression>> {
        let mut out = Vec::new();

        let expr = self.handle_expr();
        out.push(expr);
        if let Some(token) = self.peek(0)
            && matches!(token.token_type, TokenType::Comma)
        {
            self.advance(1);
            out.append(&mut self.handle_expr_list());
        }
        out
    }

    pub fn is_symbol(&self, string: &str) -> bool {
        if !(string.starts_with(['.', '_', '$'])
            || string
                .chars()
                .next()
                .unwrap()
                .is_ascii_alphabetic())
        {
            return false;
        }
        for chr in string.chars() {
            if !(chr.is_ascii_alphabetic()
                || chr.is_ascii_digit()
                || matches!(chr, '.' | '_' | '$'))
            {
                return false;
            }
        }
        true
    }

    pub fn handle_symbol_list(&mut self) -> Vec<String> {
        let mut out = Vec::new();

        let symbol = match &self.cur().token_type {
            TokenType::Name(name) => name,
            TokenType::String(string) => {
                if self.is_symbol(string) {
                    string
                } else {
                    error(self.cur().line, self.cur().col, "expected symbol name")
                }
            }
            _ => error(self.cur().line, self.cur().col, "expected symbol name"),
        };

        out.push(symbol.clone());
        self.advance(1);
        if TokenType::Comma == self.cur().token_type {
            self.advance(1);
            out.append(&mut self.handle_symbol_list());
        }

        out
    }

    pub fn handle_string_list(&mut self) -> Vec<String> {
        let mut out = Vec::new();

        let string = match &self.cur().token_type {
            TokenType::String(string) => string,
            _ => error(self.cur().line, self.cur().col, "expected string constant"),
        };

        out.push(string.clone());
        self.advance(1);
        if TokenType::Comma == self.cur().token_type {
            self.advance(1);
            out.append(&mut self.handle_string_list());
        }

        out
    }

    pub fn handle_float_list(&mut self) -> Vec<(Sign, Number)> {
        let mut out = Vec::new();

        let mut sign = Sign::None;

        match &self.cur().token_type {
            TokenType::Plus => {
                sign = Sign::Positive;
                self.advance(1);
            }
            TokenType::Minus => {
                sign = Sign::Negative;
                self.advance(1);
            }
            _ => (),
        };

        let number = match &self.cur().token_type {
            TokenType::Int(int) => Number::Int(*int),
            TokenType::Float(float) => Number::Float(float.clone()),
            _ => error(self.cur().line, self.cur().col, "expected number"),
        };

        out.push((sign, number));

        self.advance(1);
        if TokenType::Comma == self.cur().token_type {
            self.advance(1);
            out.append(&mut self.handle_float_list());
        }

        out
    }

    pub fn handle_name_vec(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        loop {
            if self.cur().token_type == TokenType::Minus {
                self.advance(1);
                if let TokenType::Name(name) = &self.cur().token_type {
                    out.push(name.clone());
                    self.advance(1);
                } else {
                    error(self.cur().line, self.cur().col, "expected name after '-'");
                }
            } else {
                break;
            }
        }
        out
    }

    pub fn handle_section(&mut self) -> DirectiveType {
        let symbol = match &self.cur().token_type {
            TokenType::Name(name) => name.clone(),
            TokenType::String(str) => {
                if self.is_symbol(str) {
                    str.clone()
                } else {
                    error(self.cur().line, self.cur().col, "expected section name")
                }
            }
            TokenType::Directive(string) => string.clone(),
            _ => error(self.cur().line, self.cur().col, "expected section name"),
        };
        self.advance(1);

        let mut name_vec = Vec::new();
        if self.cur().token_type == TokenType::Minus {
            name_vec = self.handle_name_vec();
        }

        let mut type_ = None;
        let mut expression = None;

        let string = if matches!(self.cur().token_type, TokenType::Comma) {
            self.advance(1);
            if let TokenType::String(string) = &self.cur().token_type {
                let string = string.clone();
                self.advance(1);
                Some(string)
            } else {
                error(self.cur().line, self.cur().col, "expected section flags string after ','")
            }
        } else {
            None
        };

        if matches!(self.cur().token_type, TokenType::Comma) {
            self.advance(1);
            type_ = if matches!(self.cur().token_type, TokenType::At) {
                self.advance(1);
                if let TokenType::Name(name) = &self.cur().token_type {
                    let out = Some(Type {
                        symbol: '@',
                        name: name.clone(),
                    });
                    self.advance(1);
                    out
                } else {
                    error(self.cur().line, self.cur().col, "expected section type after '@'")
                }
            } else if matches!(self.cur().token_type, TokenType::Percent) {
                self.advance(1);
                if let TokenType::Name(name) = &self.cur().token_type {
                    let out = Some(Type {
                        symbol: '%',
                        name: name.clone(),
                    });
                    self.advance(1);
                    out
                } else {
                    error(self.cur().line, self.cur().col, "expected section type after '%'")
                }
            } else {
                error(self.cur().line, self.cur().col, "expected '@' or '%' before section type")
            };
        }

        if matches!(self.cur().token_type, TokenType::Comma) {
            self.advance(1);
            expression = Some(*self.handle_expr());
            if expression
                .as_ref()
                .unwrap()
                .unary
                .atom
                == Box::new(Atom::None)
                && expression
                    .as_ref()
                    .unwrap()
                    .expr_vec
                    .is_empty()
            {
                expression = None;
            }
        }

        DirectiveType::Section(Section {
            symbol,
            name_vec,
            string,
            type_,
            expression,
        })
    }

    pub fn handle_type(&mut self) -> DirectiveType {
        let symbol = match &self.cur().token_type {
            TokenType::Name(name) => name.clone(),
            TokenType::String(str) => {
                if self.is_symbol(str) {
                    str.clone()
                } else {
                    error(self.cur().line, self.cur().col, "expected symbol name")
                }
            }
            TokenType::Directive(string) => string.clone(),
            _ => error(self.cur().line, self.cur().col, "expected symbol name"),
        };
        self.advance(1);

        let type_;

        if matches!(self.cur().token_type, TokenType::Comma) {
            self.advance(1);
            type_ = if matches!(self.cur().token_type, TokenType::At) {
                self.advance(1);
                if let TokenType::Name(name) = &self.cur().token_type {
                    let out = Some(Type {
                        symbol: '@',
                        name: name.clone(),
                    });
                    self.advance(1);
                    out
                } else {
                    error(self.cur().line, self.cur().col, "expected symbol type after '@'")
                }
            } else if matches!(self.cur().token_type, TokenType::Percent) {
                self.advance(1);
                if let TokenType::Name(name) = &self.cur().token_type {
                    let out = Some(Type {
                        symbol: '%',
                        name: name.clone(),
                    });
                    self.advance(1);
                    out
                } else {
                    error(self.cur().line, self.cur().col, "expected symbol type after '%'")
                }
            } else {
                None
            };
        } else {
            error(self.cur().line, self.cur().col, "expected ',' after symbol name")
        }

        if type_.is_none() {
            error(self.cur().line, self.cur().col, "expected symbol type such as '@function' or '@object'");
        }

        DirectiveType::Type(symbol, type_.unwrap())
    }

    pub fn handle_size(&mut self) -> DirectiveType {
        let symbol = match &self.cur().token_type {
            TokenType::Name(name) => name.clone(),
            TokenType::String(str) => {
                if self.is_symbol(str) {
                    str.clone()
                } else {
                    error(self.cur().line, self.cur().col, "expected symbol name")
                }
            }
            TokenType::Directive(string) => string.clone(),
            _ => error(self.cur().line, self.cur().col, "expected symbol name"),
        };
        self.advance(1);

        let mut expression = None;

        if matches!(self.cur().token_type, TokenType::Comma) {
            self.advance(1);
            expression = Some(*self.handle_expr());
            if expression
                .as_ref()
                .unwrap()
                .unary
                .atom
                == Box::new(Atom::None)
                && expression
                    .as_ref()
                    .unwrap()
                    .expr_vec
                    .is_empty()
            {
                expression = None;
            }
        }

        if expression.is_none() {
            error(self.cur().line, self.cur().col, "missing size expression")
        }

        DirectiveType::Size(symbol, expression.unwrap())
    }

    pub fn handle_set(&mut self) -> DirectiveType {
        let symbol = match &self.cur().token_type {
            TokenType::Name(name) => name.clone(),
            TokenType::String(str) => {
                if self.is_symbol(str) {
                    str.clone()
                } else {
                    error(self.cur().line, self.cur().col, "expected symbol name")
                }
            }
            TokenType::Directive(string) => string.clone(),
            _ => error(self.cur().line, self.cur().col, "expected symbol name"),
        };
        self.advance(1);

        let mut expression = None;

        if matches!(self.cur().token_type, TokenType::Comma) {
            self.advance(1);
            expression = Some(*self.handle_expr());
            if expression
                .as_ref()
                .unwrap()
                .unary
                .atom
                == Box::new(Atom::None)
                && expression
                    .as_ref()
                    .unwrap()
                    .expr_vec
                    .is_empty()
            {
                expression = None;
            }
        }

        if expression.is_none() {
            error(self.cur().line, self.cur().col, "missing value expression")
        }

        DirectiveType::Set(symbol, expression.unwrap())
    }

    pub fn handle_comm(&mut self) -> DirectiveType {
        let symbol = match &self.cur().token_type {
            TokenType::Name(name) => name.clone(),
            TokenType::String(str) => {
                if self.is_symbol(str) {
                    str.clone()
                } else {
                    error(self.cur().line, self.cur().col, "expected symbol name")
                }
            }
            TokenType::Directive(string) => string.clone(),
            _ => error(self.cur().line, self.cur().col, "expected symbol name"),
        };
        self.advance(1);

        let mut expression = None;

        if matches!(self.cur().token_type, TokenType::Comma) {
            self.advance(1);
            expression = Some(*self.handle_expr());
            if expression
                .as_ref()
                .unwrap()
                .unary
                .atom
                == Box::new(Atom::None)
                && expression
                    .as_ref()
                    .unwrap()
                    .expr_vec
                    .is_empty()
            {
                expression = None;
            }
        }

        if expression.is_none() {
            error(self.cur().line, self.cur().col, "missing size expression")
        }

        let mut expression2 = None;

        if matches!(self.cur().token_type, TokenType::Comma) {
            self.advance(1);
            expression2 = Some(*self.handle_expr());
            if expression2
                .as_ref()
                .unwrap()
                .unary
                .atom
                == Box::new(Atom::None)
                && expression2
                    .as_ref()
                    .unwrap()
                    .expr_vec
                    .is_empty()
            {
                error(self.cur().line, self.cur().col, "missing alignment expression after ','")
            }
        }

        DirectiveType::Comm(symbol, expression.unwrap(), expression2)
    }

    pub fn handle_align(&mut self) -> DirectiveType {
        let mut expression;

        expression = Some(*self.handle_expr());
        if expression
            .as_ref()
            .unwrap()
            .unary
            .atom
            == Box::new(Atom::None)
            && expression
                .as_ref()
                .unwrap()
                .expr_vec
                .is_empty()
        {
            expression = None;
        }

        if expression.is_none() {
            error(self.cur().line, self.cur().col, "missing alignment expression")
        }

        let mut expression2 = None;
        let mut expression3 = None;

        if matches!(self.cur().token_type, TokenType::Comma) {
            self.advance(1);
            if !matches!(self.cur().token_type, TokenType::Comma | TokenType::LE) {
                expression2 = Some(*self.handle_expr());
                if expression2
                    .as_ref()
                    .unwrap()
                    .unary
                    .atom
                    == Box::new(Atom::None)
                    && expression2
                        .as_ref()
                        .unwrap()
                        .expr_vec
                        .is_empty()
                {
                    self.advance(1);
                    expression2 = None;
                }
            }
        }

        if matches!(self.cur().token_type, TokenType::Comma) {
            self.advance(1);
            expression3 = Some(*self.handle_expr());
            if expression3
                .as_ref()
                .unwrap()
                .unary
                .atom
                == Box::new(Atom::None)
                && expression3
                    .as_ref()
                    .unwrap()
                    .expr_vec
                    .is_empty()
            {
                expression3 = None;
            }
        }

        DirectiveType::Align(expression.unwrap(), expression2, expression3)
    }
    pub fn handle_directive(&mut self) -> Directive {
        let TokenType::Directive(dir_str) = &self
            .peek(0)
            .unwrap()
            .token_type
        else {
            panic!()
        };
        let directive = DirectiveName::from(dir_str);

        match &directive {
            DirectiveName::Text | DirectiveName::Data | DirectiveName::Bss => {
                self.advance(1);
                Directive {
                    directive,
                    directive_type: DirectiveType::NoArgument,
                }
            }

            DirectiveName::Byte
            | DirectiveName::Short
            | DirectiveName::Value
            | DirectiveName::Long
            | DirectiveName::Quad
            | DirectiveName::Zero => {
                self.advance(1);
                Directive {
                    directive,
                    directive_type: DirectiveType::Data(self.handle_expr_list()),
                }
            }

            DirectiveName::Globl
            | DirectiveName::Local
            | DirectiveName::Weak
            | DirectiveName::Hidden
            | DirectiveName::Protected
            | DirectiveName::Internal => {
                self.advance(1);
                Directive {
                    directive,
                    directive_type: DirectiveType::Symbol(self.handle_symbol_list()),
                }
            }

            DirectiveName::Ascii
            | DirectiveName::Asciz
            | DirectiveName::String
            | DirectiveName::File
            | DirectiveName::Ident => {
                self.advance(1);
                Directive {
                    directive,
                    directive_type: DirectiveType::String(self.handle_string_list()),
                }
            }

            DirectiveName::Float | DirectiveName::Double => {
                self.advance(1);
                Directive {
                    directive,
                    directive_type: DirectiveType::Float(self.handle_float_list()),
                }
            }

            DirectiveName::IntelSyntax => {
                self.advance(1);
                Directive {
                    directive,
                    directive_type: DirectiveType::IntelSyntax,
                }
            }

            DirectiveName::Section => {
                self.advance(1);
                Directive {
                    directive,
                    directive_type: self.handle_section(),
                }
            }

            DirectiveName::Type => {
                self.advance(1);
                Directive {
                    directive,
                    directive_type: self.handle_type(),
                }
            }

            DirectiveName::Size => {
                self.advance(1);
                Directive {
                    directive,
                    directive_type: self.handle_size(),
                }
            }

            DirectiveName::Set => {
                self.advance(1);
                Directive {
                    directive,
                    directive_type: self.handle_set(),
                }
            }

            DirectiveName::Comm => {
                self.advance(1);
                Directive {
                    directive,
                    directive_type: self.handle_comm(),
                }
            }

            DirectiveName::P2align | DirectiveName::Balign | DirectiveName::Align => {
                self.advance(1);
                Directive {
                    directive,
                    directive_type: self.handle_align(),
                }
            }
            _ => todo!(),
        }
    }

    pub fn handle_line(&mut self) -> Vec<Line> {
        let mut out_line_vec = Vec::new();
        let mut line = Line {
            label: Vec::new(),
            statement: StatementType::None,
        };
        while let Some(token) = self.peek(0) {
            match &token.token_type {
                TokenType::Label(_) => {
                    line.label = self.handle_label();
                }
                TokenType::Directive(_) => {
                    line.statement = StatementType::Directive(self.handle_directive())
                }
                TokenType::Rep | TokenType::Mnemonic(_) => {
                    line.statement = StatementType::Instruction(self.handle_instruction())
                }

                TokenType::LE => {
                    self.advance(1);
                    out_line_vec.push(line);
                    line = Line {
                        label: Vec::new(),
                        statement: StatementType::None,
                    };
                }

                _ => {
                    println!("Token: {:?}", token);
                    error(token.line, token.col, "unexpected token; expected an instruction, directive or label");
                }
            }
        }

        out_line_vec
    }

    pub fn parse(&mut self) -> Vec<Line> {
        self.handle_line()
    }

    pub fn render_expr_vec(vec: &Vec<(Sign, Box<Unary>)>) {
        for (sign, unary) in vec {
            match sign {
                Sign::Positive => print!("+ "),
                Sign::Negative => print!("- "),
                Sign::None => (),
            }

            Self::render_unary(unary);
        }
    }

    pub fn render_expr(expr: &Expression) {
        print!("( ");
        Self::render_unary(&expr.unary);

        Self::render_expr_vec(&expr.expr_vec);
        print!(") ");
    }

    pub fn render_atom(atom: &Atom) {
        match atom {
            Atom::None => (),
            Atom::Int(int) => print!("{} ", *int),
            Atom::Char(char) => print!("{} ", *char),
            Atom::Symbol(name) => print!("'{}' ", *name),
            Atom::Expression(expr) => Self::render_expr(expr),
        }
    }

    pub fn render_unary(unary: &Unary) {
        match unary.sign {
            Sign::Positive => print!("+ "),
            Sign::Negative => print!("- "),
            Sign::None => (),
        }

        Self::render_atom(&unary.atom);
    }

    pub fn render_adress_expr(address_expr: &AddressExpr) {
        Self::render_unary(&address_expr.unary);

        match address_expr.reloc_suffix {
            RelocsuffixType::None => (),
            RelocsuffixType::Plt => print!("@ PLT "),
            RelocsuffixType::Gotpcrel => print!("@ GETPCREL "),
            RelocsuffixType::Tpoff => print!("@ tpoff "),
            RelocsuffixType::Gottpoff => print!("@ gottpoff "),
        }

        Self::render_expr_vec(&address_expr.address_expr_vec);
    }

    pub fn render_immediate(imm: &Immediate) {
        if imm.offsetflat {
            print!("OFFSET FLAT: ");
        }
        Self::render_adress_expr(&imm.address_expr);
    }

    pub fn render_memory(mem: &Memory) {
        match mem.size {
            Size::None => (),
            Size::Byte => print!("BYTE PTR "),
            Size::Word => print!("WORD PTR "),
            Size::DWord => print!("DWORD PTR "),
            Size::QWord => print!("QWORD PTR "),
            Size::XMMWord => print!("XMMWORD PTR "),
            Size::TByte => print!("TBYTE PTR "),
        }

        if mem.fs {
            print!("fs: ");
        }

        match &mem.adress_type {
            MemoryAddrType::BracketAddress(br) => {
                Parser::render_address_sum(&br.address_sum);
            }
            MemoryAddrType::Displacement(dis) => {
                Parser::render_unary(&dis.unary);

                match dis.reloc_suffix_type {
                    RelocsuffixType::None => (),
                    RelocsuffixType::Plt => print!("@ PLT "),
                    RelocsuffixType::Gotpcrel => print!("@ GETPCREL "),
                    RelocsuffixType::Tpoff => print!("@ tpoff "),
                    RelocsuffixType::Gottpoff => print!("@ gottpoff "),
                }

                if let Some(br) = dis.bracket_address.as_ref() {
                    Parser::render_bracket_address(br);
                }
            }
            MemoryAddrType::None => (),
        }
    }

    pub fn render_bracket_address(bracket_address: &BracketAddress) {
        Parser::render_address_sum(&bracket_address.address_sum);
    }

    pub fn render_address_sum(address_sum: &AddressSum) {
        print!("[ ");
        Parser::render_address_term(&address_sum.address_term);

        for (sign, term) in &address_sum.term_vec {
            match sign {
                Sign::Positive => print!("+ "),
                Sign::Negative => print!("- "),
                Sign::None => (),
            }

            Parser::render_address_term(term);
        }
        print!("] ");
    }

    pub fn render_address_term(address_term: &AddressTerm) {
        match address_term {
            AddressTerm::Base(reg) => print!("{:?} ", reg),
            AddressTerm::Index(reg, scale) => print!("{:?} * {} ", reg, scale),
            AddressTerm::Rip => print!("rip "),
            AddressTerm::Displacement(unary, rstype) => {
                Parser::render_unary(unary);
                match rstype {
                    RelocsuffixType::None => (),
                    RelocsuffixType::Plt => print!("@ PLT "),
                    RelocsuffixType::Gotpcrel => print!("@ GETPCREL "),
                    RelocsuffixType::Tpoff => print!("@ tpoff "),
                    RelocsuffixType::Gottpoff => print!("@ gottpoff "),
                }
            }
            AddressTerm::None => (),
        }
    }

    pub fn render(line_vec: Vec<Line>) {
        for (n, line) in line_vec.iter().enumerate() {
            println!("Line {}", n + 1);
            if !line.label.is_empty() {
                println!("  Labels");
                for label in &line.label {
                    println!("    {}:", label.name);
                }
            }

            match &line.statement {
                StatementType::Instruction(ins) => {
                    println!("  Instruction");
                    print!("    Mnemonic: ");
                    if ins.rep {
                        print!("rep ");
                    }
                    println!("{:?}", ins.mnemonic);
                    if !ins.operand_list.is_empty() {
                        println!("  Operands");

                        for (n, operand) in ins
                            .operand_list
                            .iter()
                            .enumerate()
                        {
                            match operand {
                                OperandType::Register(reg) => {
                                    println!("    {}: Reg) {:?}", n + 1, reg);
                                }
                                OperandType::Immediate(imm) => {
                                    print!("    {}: Imm) ", n + 1);
                                    Self::render_immediate(imm);
                                    println!();
                                }
                                OperandType::Memory(memory) => {
                                    print!("    {}: Mem) ", n + 1);
                                    Self::render_memory(memory);
                                    println!();
                                }
                            }
                        }
                    }
                }
                StatementType::Directive(dir) => todo!(),
                StatementType::None => continue,
            }
        }
    }
}
