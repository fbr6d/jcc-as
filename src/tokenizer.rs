use crate::consts::*;

#[derive(Debug, PartialEq)]
pub struct Lexeme {
    pub chunk: RawKind,
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, PartialEq)]
pub enum RawKind {
    Ident(String),
    Quote(String),
    Char(String),
    Num(String),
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

impl Tokenizer {
    pub fn new(original: String) -> Self {
        Self {
            original: original.chars().collect(),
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

    pub fn tokenize(&mut self) -> Vec<Lexeme> {
        let mut out = Vec::new();

        while let Some(chr) = self.peek(0) {
            let mut string = String::new();
            let col = self.col;
            match *chr {
                '"' => {
                    self.advance(1);

                    while let Some(chr_quote) = self.peek(0) {
                        if *chr_quote == '\"' && self.peek(-1) != Some(&'\\') {
                            break;
                        }
                        if *chr_quote == '\n' || *chr_quote == '\r' {
                            panic!("quote");
                        }
                        string.push(*chr_quote);
                        self.advance(1);
                    }
                    string.push('\"');
                    self.advance(1);

                    out.push(Lexeme {
                        chunk: RawKind::Quote(string),
                        line: self.line,
                        col,
                    });
                }

                '\'' => {
                    if let Some(chr_char) = self.peek(1)
                        && *chr_char == '\\'
                    {
                        if let Some(escaped) = self.peek(2) {
                            string.push('\\');
                            string.push(*escaped);
                            self.advance(3);

                            out.push(Lexeme {
                                chunk: RawKind::Char(string),
                                line: self.line,
                                col: self.col,
                            });
                        } else {
                            panic!("char_escape");
                        }
                    } else if let Some(chr_char) = self.peek(0) {
                        out.push(Lexeme {
                            chunk: RawKind::Char(chr_char.to_string()),
                            line: self.line,
                            col,
                        });
                        self.advance(2);
                    } else {
                        panic!("char");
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
                        chunk: RawKind::Comment(string),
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
                        chunk: RawKind::Ident(string),
                        line: self.line,
                        col,
                    });
                }

                '0'..='9' => {
                    while let Some(chr_num) = self.peek(0)
                        && matches!(*chr_num, '0'..='9' | 'a'..='f' | 'A'..='F' | 'x' | 'X' | '.')
                    {
                        string.push(*chr_num);
                        self.advance(1);
                    }

                    out.push(Lexeme {
                        chunk: RawKind::Num(string),
                        line: self.line,
                        col,
                    });
                }

                ',' | '@' | '*' | '-' | '+' | '(' | ')' | '[' | ']' | ':' => {
                    out.push(Lexeme {
                        chunk: RawKind::Punct(*chr),
                        line: self.line,
                        col,
                    });
                    self.advance(1);
                }

                '\n' => {
                    out.push(Lexeme {
                        chunk: RawKind::LE,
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
                            chunk: RawKind::LE,
                            line: self.line,
                            col,
                        });
                        self.line += 1;
                        self.advance(2);
                        self.col = 1;
                    } else {
                        panic!("le");
                    }
                }

                ' ' | '\t' => {
                    while let Some(chr_ws) = self.peek(0)
                        && matches!(*chr_ws, ' ' | '\t')
                    {
                        self.advance(1);
                    }
                    out.push(Lexeme {
                        chunk: RawKind::WS,
                        line: self.line,
                        col,
                    });
                }

                _ => panic!("unknown"),
            }
        }
        out
    }
}
