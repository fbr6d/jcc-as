use std::fmt;

use crate::error;

#[derive(Debug, PartialEq)]
pub struct Lexeme {
    pub rawkind: RawKind,
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, PartialEq)]
pub enum RawKind {
    Ident(String),
    Quote(String),
    Char(String),

    Int(u64),

    Float(String),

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
            RawKind::Float(x) => write!(f, "Float({x})"),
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

    pub fn handle_int(&mut self, string: String, col: usize) -> Vec<Lexeme> {
        let mut out = Vec::new();
        let ints = string.split_inclusive(&['+', '-'][..]);

        for int in ints {
            let (trimmed, operators) = if int.ends_with("+") {
                (int.trim_suffix("+"), Some('+'))
            } else if int.ends_with("-") {
                (int.trim_suffix("-"), Some('-'))
            } else {
                (int, None)
            };

            let u64_int = if trimmed.starts_with("0x") || trimmed.starts_with("0X") {
                if let Ok(value) = u64::from_str_radix(
                    trimmed
                        .trim_suffix("0x")
                        .trim_suffix("0X"),
                    16,
                ) {
                    value
                } else {
                    error(self.line, self.col, "Tokenizer: parse hex error");
                    0
                }
            } else if trimmed.starts_with("0b") || trimmed.starts_with("0B") {
                if let Ok(value) = u64::from_str_radix(
                    trimmed
                        .trim_suffix("0x")
                        .trim_suffix("0X"),
                    2,
                ) {
                    value
                } else {
                    error(self.line, self.col, "Tokenizer: parse bin error");
                    0
                }
            } else if trimmed.starts_with("0") {
                if let Ok(value) = u64::from_str_radix(trimmed.trim_suffix("0"), 8) {
                    value
                } else {
                    error(self.line, self.col, "Tokenizer: parse bin error");
                    0
                }
            } else {
                if let Ok(value) = trimmed.parse::<u64>() {
                    value
                } else {
                    error(self.line, self.col, "Tokenizer: parse int error");
                    0
                }
            };

            match operators {
                Some(punct) => {
                    out.push(Lexeme {
                        rawkind: RawKind::Int(u64_int),
                        line: self.line,
                        col,
                    });
                    out.push(Lexeme {
                        rawkind: RawKind::Punct(punct),
                        line: self.line,
                        col,
                    });
                }
                None => {
                    out.push(Lexeme {
                        rawkind: RawKind::Int(u64_int),
                        line: self.line,
                        col,
                    });
                }
            }
        }

        out
    }

    pub fn handle_float(&mut self, string: String, col: usize) -> Vec<Lexeme> {
        vec![Lexeme {
            rawkind: RawKind::Float(string),
            line: self.line,
            col,
        }]
    }

    pub fn tokenize(&mut self) -> Vec<Lexeme> {
        let mut out = Vec::new();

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
                                                error(self.line, col, "tokenizer: escape error");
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
                                            _ => error(self.line, col, "tokenizer: escape error"),
                                        }
                                    }
                                    _ => error(self.line, col, "tokenizer: escape error"),
                                }
                            }
                        } else if *chr_quote == '\"' {
                            break;
                        } else if *chr_quote == '\n' || *chr_quote == '\r' {
                            error(self.line, col, "tokenizer: quote error");
                        } else {
                            string.push(*chr_quote);
                            self.advance(1);
                        }
                    }
                    string.push('\"');
                    self.advance(1);

                    out.push(Lexeme {
                        rawkind: RawKind::Quote(string),
                        line: self.line,
                        col,
                    });
                }

                '\'' => {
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
                                            error(self.line, col, "tokenizer: quote error")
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
                                        _ => error(self.line, col, "tokenizer: escape error"),
                                    }
                                }
                                _ => error(self.line, col, "tokenizer: escape error"),
                            }

                            out.push(Lexeme {
                                rawkind: RawKind::Char(string),
                                line: self.line,
                                col,
                            });
                        } else {
                            error(self.line, col, "tokenizer: escape error");
                        }
                    } else if let Some(chr_char) = self.peek(1) {
                        out.push(Lexeme {
                            rawkind: RawKind::Char(chr_char.to_string()),
                            line: self.line,
                            col,
                        });
                        self.advance(2);
                    } else {
                        error(self.line, col, "tokenizer: char error");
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

                    out.push(Lexeme {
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

                    out.push(Lexeme {
                        rawkind: RawKind::Ident(string),
                        line: self.line,
                        col,
                    });
                }

                '0'..='9' => {
                    while let Some(chr_num) = self.peek(0)
                        && matches!(*chr_num, '0'..='9' | 'a'..='f' | 'A'..='F' | 'x' | 'X' | '.' | '+' | '-')
                    {
                        string.push(*chr_num);
                        self.advance(1);
                    }

                    let lexemes = if string.contains("+") || string.contains("-") {
                        if string.contains("e")
                            || string.contains("E")
                            || string.contains(".")
                                && !(string.contains("0x")
                                    || string.contains("0X")
                                    || string.contains("0b")
                                    || string.contains("0B")
                                    || string.starts_with("0"))
                        {
                            self.handle_float(string, col)
                        } else {
                            self.handle_int(string, col)
                        }
                    } else {
                        self.handle_int(string, col)
                    };

                    for lexeme in lexemes {
                        out.push(lexeme);
                    }
                }

                ',' | '@' | '*' | '-' | '+' | '(' | ')' | '[' | ']' | ':' => {
                    out.push(Lexeme {
                        rawkind: RawKind::Punct(*chr),
                        line: self.line,
                        col,
                    });
                    self.advance(1);
                }

                '\n' | '\0' => {
                    out.push(Lexeme {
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
                        out.push(Lexeme {
                            rawkind: RawKind::LE,
                            line: self.line,
                            col,
                        });
                        self.line += 1;
                        self.advance(2);
                        self.col = 1;
                    } else {
                        error(self.line, col, "tokenizer: line end error");
                    }
                }

                ' ' | '\t' => {
                    while let Some(chr_ws) = self.peek(0)
                        && matches!(*chr_ws, ' ' | '\t')
                    {
                        self.advance(1);
                    }
                    out.push(Lexeme {
                        rawkind: RawKind::WS,
                        line: self.line,
                        col,
                    });
                }

                _ => error(self.line, col, "tokenizer: unknown stream"),
            }
        }
        out
    }
}
