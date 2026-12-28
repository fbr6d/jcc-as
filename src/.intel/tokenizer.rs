use crate::expression::Sign;
use std::{
    fmt,
    num::{IntErrorKind, ParseIntError},
};

use crate::error;

#[derive(Debug, PartialEq)]
pub struct Lexeme {
    pub rawkind: RawKind,
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Float {
    integer: String,
    decimal: String,
    exponent: Option<Exponent>,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Exponent {
    sign: Sign,
    exponent: u64,
}

#[derive(Debug, PartialEq)]
pub enum RawKind {
    Ident(String),
    Quote(String),
    Char(String),

    Int(u64),

    Float(Float),

    Punct(char),
    Comment(String),
    WS,
    LE,
}

#[derive(Debug, PartialEq)]
pub struct Tokenizer {
    pub original: Vec<char>,
    pub line: usize,
    pub col: usize,
    pub index: usize,
}

impl fmt::Display for RawKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RawKind::Ident(x) => write!(f, "Ident({x})"),
            RawKind::Quote(x) => write!(f, "Quote({x})"),
            RawKind::Char(x) => write!(f, "Char({x})"),
            RawKind::Int(x) => write!(f, "Int({x})"),
            RawKind::Float(_x) => write!(f, "Float"),
            RawKind::Punct(x) => write!(f, "Punct({x})"),
            RawKind::Comment(x) => write!(f, "Comment({x})"),
            RawKind::WS => write!(f, "WS"),
            RawKind::LE => write!(f, "LE"),
        }
    }
}

impl Tokenizer {
    pub fn new(original: String) -> Self {
        let mut original: Vec<char> = original.chars().collect();
        original.push('\0');
        Self {
            original,
            line: 1,
            col: 1,
            index: 0,
        }
    }

    pub fn peek(&self, displacement: isize) -> Option<&char> {
        self.original.get(
            self.index
                .checked_add_signed(displacement)?,
        )
    }

    pub fn advance(&mut self, displacement: isize) -> Option<usize> {
        self.col = self
            .col
            .checked_add_signed(displacement)?;
        self.index = self
            .index
            .checked_add_signed(displacement)?;

        Some(self.index)
    }

    pub fn str_to_char(string: &str, index: usize) -> Option<char> {
        string.chars().nth(index)
    }

    pub fn is_exponent(&self, string: &str) -> Option<Exponent> {
        let mut index = 0;

        if Tokenizer::str_to_char(string, index).is_some_and(|c| c == 'e' || c == 'E') {
            index += 1;

            let sign = match Tokenizer::str_to_char(string, index) {
                Some('+') => {
                    index += 1;
                    Sign::Positive
                }
                Some('-') => {
                    index += 1;
                    Sign::Negative
                }
                _ => Sign::None,
            };

            let start = index;

            while let Some(chr) = Tokenizer::str_to_char(string, index)
                && chr.is_ascii_digit()
            {
                index += 1;
            }

            let exponent = match &string[start..index].parse::<u64>() {
                Ok(int) => *int,
                Err(_) => 0,
            };

            Some(Exponent { sign, exponent })
        } else {
            None
        }
    }

    pub fn is_float(&self, string: &str) -> Option<Float> {
        let mut index = 0;
        let mut start = index;

        if string.matches(".").count() > 1 {
            return None;
        }

        while let Some(chr) = Tokenizer::str_to_char(string, index)
            && chr.is_ascii_digit()
        {
            index += 1;
        }

        let integer = &string[start..index];

        if Tokenizer::str_to_char(string, index).unwrap() == '.' {
            index += 1;
            start = index;

            while let Some(chr) = Tokenizer::str_to_char(string, index)
                && chr.is_ascii_digit()
            {
                index += 1;
            }

            let decimal = &string[start..index];

            if let Some(exponent) = self.is_exponent(&string[index..]) {
                Some(Float {
                    integer: integer.to_string(),
                    decimal: decimal.to_string(),
                    exponent: Some(exponent),
                })
            } else {
                Some(Float {
                    integer: integer.to_string(),
                    decimal: decimal.to_string(),
                    exponent: None,
                })
            }
        } else if let Some(exponent) = self.is_exponent(&string[index..]) {
            Some(Float {
                integer: integer.to_string(),
                decimal: "".to_string(),
                exponent: Some(exponent),
            })
        } else {
            None
        }
    }

    pub fn is_expr(&self, string: &str) -> Option<Vec<(usize, RawKind)>> {
        let mut out = Vec::new();
        let mut index = 0;

        while let Some(chr) = Tokenizer::str_to_char(string, index) {
            match chr {
                '+' => {
                    out.push((index, RawKind::Punct('+')));
                    index += 1;
                }
                '-' => {
                    out.push((index, RawKind::Punct('-')));
                    index += 1;
                }

                _ => {
                    let start = index;
                    while let Some(chr) = Tokenizer::str_to_char(string, index)
                        && matches!(chr, '0'..='9' | 'a'..='z' | 'A'..='Z' | '_' | '.' | '$' )
                    {
                        index += 1;
                    }

                    let slice = &string[start..index];

                    match self.is_int(slice) {
                        Ok(int) => out.push((start, RawKind::Int(int))),
                        Err(e) => match e.kind() {
                            IntErrorKind::PosOverflow | IntErrorKind::NegOverflow => {
                                error(self.line, self.col, "integer constant is too large")
                            }
                            _ => {
                                if slice.starts_with(['_', '.', '$'])
                                    || slice
                                        .chars()
                                        .next()
                                        .unwrap()
                                        .is_ascii_alphabetic()
                                {
                                    out.push((start, RawKind::Ident(slice.to_string())));
                                } else {
                                    error(self.line, self.col, "invalid number")
                                }
                            }
                        },
                    }
                }
            }
        }

        Some(out)
    }

    pub fn is_int(&self, string: &str) -> Result<u64, ParseIntError> {
        if string.starts_with("0x") | string.starts_with("0X") {
            u64::from_str_radix(
                string
                    .trim_prefix("0x")
                    .trim_prefix("0X"),
                16,
            )
        } else if string.starts_with("0b") | string.starts_with("0B") {
            u64::from_str_radix(
                string
                    .trim_prefix("0b")
                    .trim_prefix("0B"),
                2,
            )
        } else if string.starts_with("0") {
            u64::from_str_radix(string, 8)
        } else {
            string.parse::<u64>()
        }
    }

    pub fn tokenize(&mut self) -> Vec<Lexeme> {
        let mut lexeme_out = Vec::new();

        while let Some(chr) = self.peek(0) {
            let mut string = String::new();
            let col = self.col;
            match *chr {
                '"' => {
                    string.push('\"');
                    self.advance(1);

                    while let Some(chr_quote) = self.peek(0) {
                        if *chr_quote == '\\' {
                            if let Some(escaped_start) = self.peek(1) {
                                string.push('\\');
                                match *escaped_start {
                                    'n' | 't' | 'r' | '\\' | '"' => {
                                        string.push(*escaped_start);
                                        self.advance(2);
                                    }
                                    '0'..='7' => {
                                        let first = *escaped_start;
                                        let second = self.peek(2);
                                        let third = self.peek(3);
                                        match (second, third) {
                                            (Some('0'..='7'), Some('0'..='7'))
                                                if matches!(first, '0'..='3') =>
                                            {
                                                string.push(first);
                                                string.push(*second.unwrap());
                                                string.push(*third.unwrap());
                                                self.advance(4);
                                            }
                                            (Some('0'..='7'), Some('0'..='7')) => {
                                                error(self.line, col, "octal escape sequence out of range");
                                            }
                                            (Some('0'..='7'), _) => {
                                                string.push(first);
                                                string.push(*second.unwrap());
                                                self.advance(3);
                                            }
                                            _ => {
                                                string.push(first);
                                                self.advance(2);
                                            }
                                        }
                                    }
                                    'x' => {
                                        string.push(*escaped_start);
                                        let first = self.peek(2);
                                        let second = self.peek(3);
                                        match (first, second) {
                                            (
                                                Some('1'..='9' | 'a'..='f' | 'A'..='F'),
                                                Some('0'..='9' | 'a'..='f' | 'A'..='F'),
                                            ) => {
                                                string.push(*first.unwrap());
                                                string.push(*second.unwrap());
                                                self.advance(4);
                                            }
                                            (Some('0'..='9' | 'a'..='f' | 'A'..='F'), _) => {
                                                string.push(*first.unwrap());
                                                self.advance(3);
                                            }
                                            _ => error(self.line, col, "\\x used with no following hex digits"),
                                        }
                                    }
                                    _ => error(self.line, col, "unknown escape sequence in string"),
                                }
                            }
                        } else if *chr_quote == '\"' {
                            break;
                        } else if *chr_quote == '\n' || *chr_quote == '\r' {
                            error(self.line, col, "missing terminating '\"' character");
                        } else {
                            string.push(*chr_quote);
                            self.advance(1);
                        }
                    }
                    string.push('\"');
                    self.advance(1);

                    lexeme_out.push(Lexeme {
                        rawkind: RawKind::Quote(string),
                        line: self.line,
                        col,
                    });
                }

                '\'' => {
                    if let Some(chr_char) = self.peek(1)
                        && *chr_char == '\n'
                    {
                        error(self.line, col, "missing character after '\''")
                    }
                    if let Some(chr_char) = self.peek(1)
                        && *chr_char == '\\'
                    {
                        if let Some(escaped_start) = self.peek(2) {
                            string.push('\\');
                            match *escaped_start {
                                'n' | 't' | 'r' | '\\' | '"' => {
                                    string.push(*escaped_start);
                                    self.advance(3);
                                }
                                '0'..='7' => {
                                    let first = *escaped_start;
                                    let second = self.peek(3);
                                    let third = self.peek(4);
                                    match (second, third) {
                                        (Some('0'..='7'), Some('0'..='7'))
                                            if matches!(first, '0'..='3') =>
                                        {
                                            string.push(first);
                                            string.push(*second.unwrap());
                                            string.push(*third.unwrap());
                                            self.advance(5);
                                        }
                                        (Some('0'..='7'), Some('0'..='7')) => {
                                            error(self.line, col, "octal escape sequence out of range")
                                        }
                                        (Some('0'..='7'), _) => {
                                            string.push(first);
                                            string.push(*second.unwrap());
                                            self.advance(4);
                                        }
                                        _ => {
                                            string.push(first);
                                            self.advance(3);
                                        }
                                    }
                                }
                                'x' => {
                                    string.push(*escaped_start);
                                    let first = self.peek(3);
                                    let second = self.peek(4);
                                    match (first, second) {
                                        (
                                            Some('0'..='9' | 'a'..='f' | 'A'..='F'),
                                            Some('0'..='9' | 'a'..='f' | 'A'..='F'),
                                        ) => {
                                            string.push(*first.unwrap());
                                            string.push(*second.unwrap());
                                            self.advance(5);
                                        }
                                        (Some('0'..='9' | 'a'..='f' | 'A'..='F'), _) => {
                                            string.push(*first.unwrap());
                                            self.advance(4);
                                        }
                                        _ => error(self.line, col, "\\x used with no following hex digits"),
                                    }
                                }
                                _ => error(self.line, col, "unknown escape sequence in character constant"),
                            }

                            lexeme_out.push(Lexeme {
                                rawkind: RawKind::Char(string),
                                line: self.line,
                                col,
                            });
                        } else {
                            error(self.line, col, "incomplete escape sequence at end of file");
                        }
                    } else if let Some(chr_char) = self.peek(1) {
                        lexeme_out.push(Lexeme {
                            rawkind: RawKind::Char(chr_char.to_string()),
                            line: self.line,
                            col,
                        });
                        self.advance(2);
                    } else {
                        error(self.line, col, "missing character after '\'' at end of file");
                    }
                }

                '#' => {
                    while let Some(chr_comment) = self.peek(0) {
                        if *chr_comment == '\n' || *chr_comment == '\r' {
                            break;
                        }
                        string.push(*chr_comment);
                        self.advance(1);
                    }

                    lexeme_out.push(Lexeme {
                        rawkind: RawKind::Comment(string),
                        line: self.line,
                        col,
                    });
                }

                'a'..='z' | 'A'..='Z' | '_' | '.' | '$' => {
                    while let Some(chr_ident) = self.peek(0)
                        && matches!(*chr_ident, 'a'..='z' | 'A'..='Z' | '_' | '.' | '$' | '0'..='9')
                    {
                        string.push(*chr_ident);
                        self.advance(1);
                    }
                    if string.eq("st") {
                        while let Some(ws) = self.peek(0)
                            && (*ws == ' ' || *ws == '\t')
                        {
                            self.advance(1);
                        }
                        if let Some(chr) = self.peek(0)
                            && *chr == '('
                        {
                            self.advance(1);
                            string.push('(');
                            while let Some(ws) = self.peek(0)
                                && (*ws == ' ' || *ws == '\t')
                            {
                                self.advance(1);
                            }
                            if let Some(num) = self.peek(0)
                                && matches!(*num, '0'..='7')
                            {
                                string.push(*num);
                                self.advance(1);
                            } else {
                                error(self.line, col, "expected x87 register number 0-7 after 'st('")
                            }
                            while let Some(rightparent) = self.peek(0)
                                && *rightparent != ')'
                            {
                                if !(*rightparent == ' ' || *rightparent == '\t') {
                                    error(self.line, col, "missing ')' after x87 register number");
                                }
                                self.advance(1);
                            }
                            string.push(')');
                            self.advance(1);
                        }
                    }

                    lexeme_out.push(Lexeme {
                        rawkind: RawKind::Ident(string),
                        line: self.line,
                        col,
                    });
                }

                '0'..='9' => {
                    while let Some(chr_num) = self.peek(0)
                        && matches!(*chr_num, '0'..='9' | 'a'..='z' | 'A'..='X' | '.' | '+' | '-' | '$' | '_')
                    {
                        string.push(*chr_num);
                        self.advance(1);
                    }

                    if let Ok(int) = self.is_int(&string) {
                        lexeme_out.push(Lexeme {
                            rawkind: RawKind::Int(int),
                            line: self.line,
                            col,
                        });
                    } else if let Some(float) = self.is_float(&string) {
                        lexeme_out.push(Lexeme {
                            rawkind: RawKind::Float(float),
                            line: self.line,
                            col,
                        });
                    } else if let Some(vec) = self.is_expr(&string) {
                        for (delta, rawkind) in vec {
                            lexeme_out.push(Lexeme {
                                rawkind,
                                line: self.line,
                                col: col + delta,
                            });
                        }
                    } else {
                        error(self.line, col, "invalid numeric constant");
                    }
                }

                ',' | '@' | '*' | '-' | '+' | '(' | ')' | '[' | ']' | ':' | '%' => {
                    lexeme_out.push(Lexeme {
                        rawkind: RawKind::Punct(*chr),
                        line: self.line,
                        col,
                    });
                    self.advance(1);
                }

                '\n' | '\0' => {
                    lexeme_out.push(Lexeme {
                        rawkind: RawKind::LE,
                        line: self.line,
                        col,
                    });
                    self.line += 1;
                    self.advance(1);
                    self.col = 1;
                }

                '\r' => {
                    if self.peek(1) == Some(&'\n') {
                        lexeme_out.push(Lexeme {
                            rawkind: RawKind::LE,
                            line: self.line,
                            col,
                        });
                        self.line += 1;
                        self.advance(2);
                        self.col = 1;
                    } else {
                        error(self.line, col, "stray '\\r' without '\\n'");
                    }
                }

                ' ' | '\t' => {
                    while let Some(chr_ws) = self.peek(0)
                        && matches!(*chr_ws, ' ' | '\t')
                    {
                        self.advance(1);
                    }
                    lexeme_out.push(Lexeme {
                        rawkind: RawKind::WS,
                        line: self.line,
                        col,
                    });
                }

                _ => error(self.line, col, "invalid character"),
            }
        }
        lexeme_out
    }
}
