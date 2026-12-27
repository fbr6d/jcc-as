use crate::consts::*;
use crate::error;
use crate::tokenizer::*;

#[derive(Debug, PartialEq)]
pub struct Token {
    pub token_type: TokenType,
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, PartialEq)]
pub enum TokenType {
    Name(String),
    Label(String),
    Directive(String),
    Mnemonic(String),
    Register(String),

    Rep,
    OffsetFlat,
    Fs,
    Byte,
    Word,
    DWord,
    QWord,
    XmmWord,
    TByte,

    Plt,
    Gotpcrel,
    Tpoff,
    Gottpoff,

    At,
    Percent,
    Comma,
    Mul,
    Minus,
    Plus,
    LeftParent,
    RightParent,
    LeftBracket,
    RightBracket,

    Int(u64),
    Float(Float),
    Char(char),
    String(String),

    LE,
}

// impl fmt::Display for TokenType {
//     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//         use TokenType::*;
//         match self {
//             Name(x) => write!(f, "Name({x})"),
//             Label(x) => write!(f, "Label({x})"),
//             Directive(x) => write!(f, "Directive({x})"),
//             Mnemonic(x) => write!(f, "Mnemonic({x})"),
//             Register(x) => write!(f, "Register({x})"),
//
//             Rep => write!(f, "rep"),
//             OffsetFlat => write!(f, "OFFSET FLAT:"),
//             Fs => write!(f, "fs:"),
//             Byte => write!(f, "BYTE PTR"),
//             Word => write!(f, "WORD PTR"),
//             DWord => write!(f, "DWORD PTR"),
//             QWord => write!(f, "QWORD PTR"),
//             XmmWord => write!(f, "XMMWORD PTR"),
//             TByte => write!(f, "TBYTE PTR"),
//
//             Comma => write!(f, ","),
//             At => write!(f, "@"),
//             Mul => write!(f, "*"),
//             Minus => write!(f, "-"),
//             Plus => write!(f, "+"),
//             LeftParent => write!(f, "("),
//             RightParent => write!(f, ")"),
//             LeftbBracket => write!(f, "["),
//             RightBracket => write!(f, "]"),
//
//             Int(x) => write!(f, "Int({x})"),
//             Float(x) => write!(f, "Float"),
//             Char(x) => write!(f, "Char({})", *x as u32),
//             String(x) => write!(f, "String({x})"),
//
//             LE => write!(f, "LE"),
//
//             None => write!(f, "None"),
//         }
//     }

// fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//     use TokenType::*;
//     match self {
//         Name(x) => write!(f, "{x}"),
//         Label(x) => write!(f, "{x}"),
//         Directive(x) => write!(f, "{x}"),
//         Mnemonic(x) => write!(f, "{x}"),
//         Register(x) => write!(f, "{x}"),
//
//         Rep => write!(f, "rep"),
//         OffsetFlat => write!(f, "OFFSET FLAT:"),
//         Fs => write!(f, "fs:"),
//         Byte => write!(f, "BYTE PTR"),
//         Word => write!(f, "WORD PTR"),
//         DWord => write!(f, "DWORD PTR"),
//         QWord => write!(f, "QWORD PTR"),
//         XmmWord => write!(f, "XMMWORD PTR"),
//         TByte => write!(f, "TBYTE PTR"),
//
//         Comma => write!(f, ","),
//         At => write!(f, "@"),
//         Mul => write!(f, "*"),
//         Minus => write!(f, "-"),
//         Plus => write!(f, "+"),
//         LeftParent => write!(f, "("),
//         RightParent => write!(f, ")"),
//         LeftbBracket => write!(f, "["),
//         RightBracket => write!(f, "]"),
//
//         Int(x) => write!(f, "{x}"),
//         Float(x) => write!(f, "{x}"),
//         Char(x) => write!(f, "{}", *x as u32),
//         String(x) => write!(f, "{x}"),
//
//         Comment(x) => write!(f, "{x}"),
//
//         WS => write!(f, " "),
//
//         LE => writeln!(f),
//
//         None => write!(f, "None"),
//     }
// }
// }

#[derive(Debug)]
pub struct Lexer {
    lexemes: Vec<Lexeme>,

    index: usize,
}

impl Lexer {
    pub fn from(lexemes: Vec<Lexeme>) -> Self {
        Self { lexemes, index: 0 }
    }

    pub fn peek(&self, displacement: isize) -> Option<&Lexeme> {
        self.lexemes.get(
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

    pub fn check_rs(&self) -> bool {
        if let Some(l) = self.peek(1) {
            matches!(l.rawkind, RawKind::WS)
        } else {
            false
        }
    }

    pub fn lex(&mut self) -> Vec<Token> {
        let mut out = Vec::new();
        let mut first = true;

        while let Some(lexeme) = self.peek(0) {
            let line = lexeme.line;
            let col = lexeme.col;

            match &lexeme.rawkind {
                RawKind::Ident(ident) => {
                    if (matches!(self.peek(1), Some(lex) if matches!(&lex.rawkind, RawKind::Punct(c) if *c == ':'))
                        || matches!(self.peek(2), Some(lex) if matches!(&lex.rawkind, RawKind::Punct(c) if *c == ':')))
                        && !ident.eq("fs")
                    {
                        out.push(Token {
                            token_type: TokenType::Label(ident.to_string()),
                            line,
                            col,
                        });

                        if matches!(self.peek(1), Some(lex) if matches!(&lex.rawkind, RawKind::Punct(c) if *c == ':'))
                        {
                            self.advance(2);
                            continue;
                        } else if matches!(self.peek(2), Some(lex) if matches!(&lex.rawkind, RawKind::Punct(c) if *c == ':'))
                        {
                            self.advance(3);
                            continue;
                        }
                    } else {
                        if DIRECTIVES.contains(&&ident[..]) {
                            if first {
                                if ident.eq(".text") || ident.eq(".data") || ident.eq(".bss") {
                                    out.push(Token {
                                        token_type: TokenType::Directive(ident.to_string()),
                                        line,
                                        col,
                                    });
                                    first = false;
                                    self.advance(1);
                                    continue;
                                } else if self.check_rs() {
                                    if ident.eq(".intel_syntax") {
                                        if matches!(self.peek(2), Some(lex) if matches!(&lex.rawkind, RawKind::Ident(s) if s.eq("noprefix")))
                                        {
                                            out.push(Token {
                                                token_type: TokenType::Directive(
                                                    ".intel_syntax".to_string(),
                                                ),
                                                line,
                                                col,
                                            });
                                            first = false;
                                            self.advance(3);
                                            continue;
                                        } else {
                                            error(line, col, "expected 'noprefix' after '.intel_syntax'");
                                        }
                                    } else {
                                        out.push(Token {
                                            token_type: TokenType::Directive(ident.to_string()),
                                            line,
                                            col,
                                        });
                                        first = false;
                                        self.advance(2);
                                        continue;
                                    }
                                } else {
                                    error(
                                        line,
                                        col,
                                        "expected whitespace after directive name",
                                    );
                                }
                            } else {
                                out.push(Token {
                                    token_type: TokenType::Name(ident.to_string()),
                                    line,
                                    col,
                                });
                                first = false;
                                self.advance(1);
                                continue;
                            }
                        } else if MNEMONICS.contains(&&ident[..]) {
                            if first {
                                if NO_OPERAND_MNEMONICS.contains(&&ident[..]) {
                                    out.push(Token {
                                        token_type: TokenType::Mnemonic(ident.to_string()),
                                        line,
                                        col,
                                    });
                                    first = false;
                                    self.advance(1);
                                    continue;
                                } else {
                                    if self.check_rs() {
                                        out.push(Token {
                                            token_type: TokenType::Mnemonic(ident.to_string()),
                                            line,
                                            col,
                                        });
                                        first = false;
                                        self.advance(2);
                                        continue;
                                    } else {
                                        error(
                                            line,
                                            col,
                                            "expected whitespace after instruction mnemonic",
                                        );
                                    }
                                }
                            } else {
                                out.push(Token {
                                    token_type: TokenType::Name(ident.to_string()),
                                    line,
                                    col,
                                });
                                first = false;
                                self.advance(1);
                                continue;
                            }
                        } else if REGISTERS.contains(&&ident[..]) {
                            out.push(Token {
                                token_type: TokenType::Register(ident.to_string()),
                                line,
                                col,
                            });
                            first = false;
                            self.advance(1);
                            continue;
                        } else if ident.eq("rep") {
                            if matches!(self.peek(2), Some(lex) if matches!(&lex.rawkind, RawKind::Ident(str) if str.eq("movsb")))
                            {
                                out.push(Token {
                                    token_type: TokenType::Rep,
                                    line,
                                    col,
                                });
                                first = false;
                                self.advance(3);
                                continue;
                            } else {
                                error(line, col, "'rep' is only supported before 'movsb'");
                            }
                        } else if ident.eq("BYTE") {
                            if matches!(self.peek(2), Some(lex) if matches!(&lex.rawkind, RawKind::Ident(str) if str.eq("PTR")))
                            {
                                out.push(Token {
                                    token_type: TokenType::Byte,
                                    line,
                                    col,
                                });
                                first = false;
                                self.advance(3);
                                continue;
                            } else {
                                error(line, col, "expected 'PTR' after 'BYTE'");
                            }
                        } else if ident.eq("WORD") {
                            if matches!(self.peek(2), Some(lex) if matches!(&lex.rawkind, RawKind::Ident(str) if str.eq("PTR")))
                            {
                                out.push(Token {
                                    token_type: TokenType::Word,
                                    line,
                                    col,
                                });
                                first = false;
                                self.advance(3);
                                continue;
                            } else {
                                error(line, col, "expected 'PTR' after 'WORD'");
                            }
                        } else if ident.eq("DWORD") {
                            if matches!(self.peek(2), Some(lex) if matches!(&lex.rawkind, RawKind::Ident(str) if str.eq("PTR")))
                            {
                                out.push(Token {
                                    token_type: TokenType::DWord,
                                    line,
                                    col,
                                });
                                first = false;
                                self.advance(3);
                                continue;
                            } else {
                                error(line, col, "expected 'PTR' after 'DWORD'");
                            }
                        } else if ident.eq("QWORD") {
                            if matches!(self.peek(2), Some(lex) if matches!(&lex.rawkind, RawKind::Ident(str) if str.eq("PTR")))
                            {
                                out.push(Token {
                                    token_type: TokenType::QWord,
                                    line,
                                    col,
                                });
                                first = false;
                                self.advance(3);
                                continue;
                            } else {
                                error(line, col, "expected 'PTR' after 'QWORD'");
                            }
                        } else if ident.eq("XMMWORD") {
                            if matches!(self.peek(2), Some(lex) if matches!(&lex.rawkind, RawKind::Ident(str) if str.eq("PTR")))
                            {
                                out.push(Token {
                                    token_type: TokenType::XmmWord,
                                    line,
                                    col,
                                });
                                first = false;
                                self.advance(3);
                                continue;
                            } else {
                                error(line, col, "expected 'PTR' after 'XMMWORD'");
                            }
                        } else if ident.eq("TBYTE") {
                            if matches!(self.peek(2), Some(lex) if matches!(&lex.rawkind, RawKind::Ident(str) if str.eq("PTR")))
                            {
                                out.push(Token {
                                    token_type: TokenType::TByte,
                                    line,
                                    col,
                                });
                                first = false;
                                self.advance(3);
                                continue;
                            } else {
                                error(line, col, "expected 'PTR' after 'TBYTE'");
                            }
                        } else if ident.eq("fs") {
                            if matches!(self.peek(2), Some(lex) if matches!(lex.rawkind, RawKind::Punct(punct) if punct == ':'))
                            {
                                out.push(Token {
                                    token_type: TokenType::Fs,
                                    line,
                                    col,
                                });
                                first = false;
                                self.advance(3);
                                continue;
                            } else if matches!(self.peek(1), Some(lex) if matches!(lex.rawkind, RawKind::Punct(punct) if punct == ':'))
                            {
                                out.push(Token {
                                    token_type: TokenType::Fs,
                                    line,
                                    col,
                                });
                                first = false;
                                self.advance(2);
                                continue;
                            } else {
                                error(line, col, "expected ':' after 'fs'");
                            }
                        } else if ident.eq("OFFSET") {
                            if matches!(self.peek(2), Some(lex) if matches!(&lex.rawkind, RawKind::Ident(str) if str.eq("FLAT")))
                                && matches!(self.peek(3), Some(lex) if matches!(lex.rawkind, RawKind::Punct(punct) if punct == ':'))
                            {
                                out.push(Token {
                                    token_type: TokenType::OffsetFlat,
                                    line,
                                    col,
                                });
                                first = false;
                                self.advance(4);
                                continue;
                            } else if matches!(self.peek(2), Some(lex) if matches!(&lex.rawkind, RawKind::Ident(str) if str.eq("FLAT")))
                                && matches!(self.peek(4), Some(lex) if matches!(lex.rawkind, RawKind::Punct(punct) if punct == ':'))
                            {
                                out.push(Token {
                                    token_type: TokenType::OffsetFlat,
                                    line,
                                    col,
                                });
                                first = false;
                                self.advance(5);
                                continue;
                            } else {
                                error(line, col, "expected 'FLAT:' after 'OFFSET'");
                            }
                        } else {
                            out.push(Token {
                                token_type: TokenType::Name(ident.to_string()),
                                line,
                                col,
                            });
                            first = false;
                            self.advance(1);
                            continue;
                        }
                    }
                }

                RawKind::Quote(quote) => {
                    if matches!(self.peek(1), Some(lex) if matches!(&lex.rawkind, RawKind::Punct(c) if *c == ':'))
                        || matches!(self.peek(2), Some(lex) if matches!(&lex.rawkind, RawKind::Punct(c) if *c == ':'))
                    {
                        let trim = quote
                            .trim_prefix("\"")
                            .trim_suffix("\"")
                            .to_string();

                        if !(trim.starts_with(['.', '_', '$'])
                            || trim
                                .chars()
                                .next()
                                .unwrap()
                                .is_ascii_alphabetic())
                        {
                            error(line, col, "label name must start with a letter, '.', '_' or '$'")
                        }
                        for chr in trim.chars() {
                            if !(chr.is_ascii_alphabetic()
                                || chr.is_ascii_digit()
                                || matches!(chr, '.' | '_' | '$'))
                            {
                                error(line, col, "invalid character in label name")
                            }
                        }

                        out.push(Token {
                            token_type: TokenType::Label(
                                quote
                                    .trim_prefix("\"")
                                    .trim_suffix("\"")
                                    .to_string(),
                            ),
                            line,
                            col,
                        });

                        if matches!(self.peek(1), Some(lex) if matches!(&lex.rawkind, RawKind::Punct(c) if *c == ':'))
                        {
                            self.advance(2);
                            continue;
                        } else if matches!(self.peek(2), Some(lex) if matches!(&lex.rawkind, RawKind::Punct(c) if *c == ':'))
                        {
                            self.advance(3);
                            continue;
                        }
                    } else {
                        out.push(Token {
                            token_type: TokenType::String(
                                quote
                                    .trim_prefix("\"")
                                    .trim_suffix("\"")
                                    .to_string(),
                            ),
                            line,
                            col,
                        });
                        first = false;
                        self.advance(1);
                        continue;
                    }
                }
                RawKind::Char(char) => {
                    if char.eq("\\n") {
                        out.push(Token {
                            token_type: TokenType::Char('\n'),
                            line,
                            col,
                        });
                        first = false;
                        self.advance(1);
                        continue;
                    } else if char.eq("\\t") {
                        out.push(Token {
                            token_type: TokenType::Char('\t'),
                            line,
                            col,
                        });
                        first = false;
                        self.advance(1);
                        continue;
                    } else if char.eq("\\r") {
                        out.push(Token {
                            token_type: TokenType::Char('\r'),
                            line,
                            col,
                        });
                        first = false;
                        self.advance(1);
                        continue;
                    } else if char.eq("\\\\") {
                        out.push(Token {
                            token_type: TokenType::Char('\\'),
                            line,
                            col,
                        });
                        first = false;
                        self.advance(1);
                        continue;
                    } else if char.eq("\\\"") {
                        out.push(Token {
                            token_type: TokenType::Char('\"'),
                            line,
                            col,
                        });
                        first = false;
                        self.advance(1);
                        continue;
                    }

                    if char.starts_with("\\") {
                        if char.starts_with("\\x") {
                            let chr = char::from_u32(
                                u32::from_str_radix(
                                    char.strip_prefix("\\x")
                                        .unwrap_or_else(|| {
                                            error(line, col, "invalid hex escape in character constant");
                                        }),
                                    16,
                                )
                                .unwrap_or_else(|_| {
                                    error(line, col, "invalid hex escape in character constant");
                                }),
                            )
                            .unwrap_or_else(|| {
                                error(line, col, "character constant out of range");
                            });
                            out.push(Token {
                                token_type: TokenType::Char(chr),
                                line,
                                col,
                            });
                            first = false;
                        } else {
                            let chr = char::from_u32(
                                u32::from_str_radix(
                                    char.strip_prefix("\\")
                                        .unwrap_or_else(|| {
                                            error(line, col, "empty escape sequence in character constant");
                                        }),
                                    8,
                                )
                                .unwrap_or_else(|_| {
                                    error(line, col, "invalid octal escape in character constant");
                                }),
                            )
                            .unwrap_or_else(|| {
                                error(line, col, "character constant out of range");
                            });
                            out.push(Token {
                                token_type: TokenType::Char(chr),
                                line,
                                col,
                            });
                            first = false;
                        }
                    } else {
                        out.push(Token {
                            token_type: TokenType::Char(
                                char.parse()
                                    .unwrap_or_else(|_| {
                                        error(line, col, "invalid character constant");
                                    }),
                            ),
                            line,
                            col,
                        });
                        first = false;
                    }
                    self.advance(1);
                }

                RawKind::Int(num) => {
                    out.push(Token {
                        token_type: TokenType::Int(*num),
                        line,
                        col,
                    });
                    first = false;
                    self.advance(1);
                }

                RawKind::Float(float) => {
                    out.push(Token {
                        token_type: TokenType::Float(float.clone()),
                        line,
                        col,
                    });
                    first = false;
                    self.advance(1);
                }

                RawKind::Punct('@') => {
                    if matches!(self.peek(2), Some(lex) if matches!(&lex.rawkind, RawKind::Ident(ident) if ident.eq("PLT")))
                    {
                        out.push(Token {
                            token_type: TokenType::Plt,
                            line,
                            col,
                        });
                        first = false;
                        self.advance(3);
                        continue;
                    } else if matches!(self.peek(1), Some(lex) if matches!(&lex.rawkind, RawKind::Ident(ident) if ident.eq("PLT")))
                    {
                        out.push(Token {
                            token_type: TokenType::Plt,
                            line,
                            col,
                        });
                        first = false;
                        self.advance(2);
                        continue;
                    }

                    if matches!(self.peek(2), Some(lex) if matches!(&lex.rawkind, RawKind::Ident(ident) if ident.eq("GOTPCREL")))
                    {
                        out.push(Token {
                            token_type: TokenType::Gotpcrel,
                            line,
                            col,
                        });
                        first = false;
                        self.advance(3);
                        continue;
                    } else if matches!(self.peek(1), Some(lex) if matches!(&lex.rawkind, RawKind::Ident(ident) if ident.eq("GOTPCREL")))
                    {
                        out.push(Token {
                            token_type: TokenType::Gotpcrel,
                            line,
                            col,
                        });
                        first = false;
                        self.advance(2);
                        continue;
                    }

                    if matches!(self.peek(2), Some(lex) if matches!(&lex.rawkind, RawKind::Ident(ident) if ident.eq("tpoff")))
                    {
                        out.push(Token {
                            token_type: TokenType::Tpoff,
                            line,
                            col,
                        });
                        first = false;
                        self.advance(3);
                        continue;
                    } else if matches!(self.peek(1), Some(lex) if matches!(&lex.rawkind, RawKind::Ident(ident) if ident.eq("tpoff")))
                    {
                        out.push(Token {
                            token_type: TokenType::Tpoff,
                            line,
                            col,
                        });
                        first = false;
                        self.advance(2);
                        continue;
                    }

                    if matches!(self.peek(2), Some(lex) if matches!(&lex.rawkind, RawKind::Ident(ident) if ident.eq("gottpoff")))
                    {
                        out.push(Token {
                            token_type: TokenType::Gottpoff,
                            line,
                            col,
                        });
                        first = false;
                        self.advance(3);
                        continue;
                    } else if matches!(self.peek(1), Some(lex) if matches!(&lex.rawkind, RawKind::Ident(ident) if ident.eq("gottpoff")))
                    {
                        out.push(Token {
                            token_type: TokenType::Gottpoff,
                            line,
                            col,
                        });
                        first = false;
                        self.advance(2);
                        continue;
                    } else {
                        out.push(Token {
                            token_type: TokenType::At,
                            line,
                            col,
                        });
                        first = false;
                        self.advance(1);
                        continue;
                    }
                }

                RawKind::Punct(punct) => {
                    let out_punct = match *punct {
                        '%' => TokenType::Percent,
                        ',' => TokenType::Comma,
                        '*' => TokenType::Mul,
                        '+' => TokenType::Plus,
                        '-' => TokenType::Minus,
                        '(' => TokenType::LeftParent,
                        ')' => TokenType::RightParent,
                        '[' => TokenType::LeftBracket,
                        ']' => TokenType::RightBracket,
                        _ => error(line, col, "unexpected punctuation character"),
                    };
                    out.push(Token {
                        token_type: out_punct,
                        line,
                        col,
                    });
                    first = false;
                    self.advance(1);
                }

                RawKind::Comment(_comment) => {
                    // out.push(Token {
                    //     token_type: TokenType::Comment(comment.clone()),
                    //     line,
                    //     col,
                    // });
                    self.advance(1);
                }

                RawKind::WS => {
                    self.advance(1);
                }

                RawKind::LE => {
                    first = true;
                    if !out.is_empty() {
                        if !matches!(out.last().unwrap().token_type, TokenType::LE) {
                            out.push(Token {
                                token_type: TokenType::LE,
                                line,
                                col,
                            });
                        }
                    } else {
                        if !out.is_empty() {
                            out.push(Token {
                                token_type: TokenType::LE,
                                line,
                                col,
                            });
                        }
                    }
                    self.advance(1);
                }
            }
        }

        out
    }
}
