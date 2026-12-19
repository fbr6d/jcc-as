use std::str::FromStr;
use strum::{EnumString, VariantNames};

use crate::consts::*;

#[derive(Debug)]
pub struct Token {
    pub t_type: TokenType,
    line: usize,
    col: usize,
    len: usize,
}

#[derive(Debug)]
pub enum TokenType {
    IntelSyntax,
    Noprefix,

    Name(String),

    Mnemonic(Mnemonic), // mov, movabs ...
    Rep,                // rep
    Movsb,              // movsb

    Directive(Directive), // .text, .data ...

    Register(Register), // rax, rcx ...

    Offset,
    Flat,

    Num(String),
    Char(char),
    Quote(String),

    Size(Size), // BYTE, WORD ...
    Ptr,        // PTR

    Plt,      // PLT
    Gotpcrel, // GOTPCREL
    Tpoff,    // TPOFF
    Gottpoff, // GOTTPOFF

    Fs, // fs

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

    LineEnd,

    WhiteSpace,

    Unknown(char),
}

#[derive(Debug, PartialEq, EnumString, VariantNames)]
#[strum(ascii_case_insensitive)]
#[rustfmt::skip]
pub enum Register {
    Rax, Rcx, Rdx, Rbx, Rsp, Rbp, Rsi, Rdi, Eax, Ecx, Edx, Ebx, Esp, Ebp, Esi, Edi, Ax, Cx, Dx, Bx, Sp, Bp, Si, Di, Al, Cl, Dl, Bl, Ah, Ch, Dh, Bh, Spl, Bpl, Sil, Dil, R8, R8d, R8w, R8b, R9, R9d, R9w, R9b, R10, R10d, R10w, R10b, R11, R11d, R11w, R11b, R12, R12d, R12w, R12b, R13, R13d, R13w, R13b, R14, R14d, R14w, R14b, R15, R15d, R15w, R15b, Xmm0, Xmm1, Xmm2, Xmm3, Xmm4, Xmm5, Xmm6, Xmm7, Xmm8, Xmm9, Xmm10, Xmm11, Xmm12, Xmm13, Xmm14, Xmm15, St, St0, St1, St2, St3, St4, St5, St6, St7, 
}

#[derive(Debug)]
#[rustfmt::skip]
pub enum Size {
    Byte,
    Word,
    Dword,
    Qword,
    XmmWord,
    TByte
}

#[derive(Debug, PartialEq, EnumString, VariantNames)]
#[strum(ascii_case_insensitive)]
#[rustfmt::skip]
pub enum Directive {
    Text, Data, Bss, Byte, Short, Value, Long, Quad, Zero, Globl, Local, Weak, Hidden, Protected, Internal, Ascii, Asciz, String, File, Ident, Float, Double, P2align, Balign, Align, IntelSyntax, Section, Type, Size, Set, Comm,
}

#[derive(Debug, PartialEq, EnumString, VariantNames)]
#[strum(ascii_case_insensitive)]
#[rustfmt::skip]
pub enum Mnemonic {
    Mov, Movabs, Movzx, Movsx, Movsxd, Lea, Push, Pop, Cdqe, Cwde, Add, Sub, Adc, Sbb, Inc, Dec, Neg, Not, And, Or, Xor, Shl, Sal, Shr, Sar, Imul, Mul, Div, Idiv, Cbw, Cwd, Cqo, Cdq, Cmp, Test, Movsb, Cld, Std, Leave, Nop, Syscall, Ud2, Jmp, Call, Ret, Movss, Movsd, Movaps, Movd, Movq, Cvtsi2ss, Cvtsi2sd, Cvttss2si, Cvttsd2si, Cvtss2sd, Cvtsd2ss, Addss, Addsd, Subss, Subsd, Mulss, Mulsd, Divss, Divsd, Sqrtss, Sqrtsd, Ucomiss, Ucomisd, Comiss, Comisd, Xorps, Xorpd, Pxor, Fld, Fstp, Fild, Fistp, Fld1, Fldz, Faddp, Fsubp, Fsubrp, Fmulp, Fdivp, Fdivrp, Fucomip, Fxch, Fchs, Fnstcw, Fldcw, Jo, Jno, Jb, Jc, Jnae, Jae, Jnb, Jnc, Je, Jz, Jne, Jnz, Jbe, Jna, Ja, Jnbe, Js, Jns, Jp, Jpe, Jnp, Jpo, Jl, Jnge, Jge, Jnl, Jle, Jng, Jg, Jnle, Seto, Setno, Setb, Setc, Setnae, Setae, Setnb, Setnc, Sete, Setz, Setne, Setnz, Setbe, Setna, Seta, Setnbe, Sets, Setns, Setp, Setpe, Setnp, Setpo, Setl, Setnge, Setge, Setnl, Setle, Setng, Setg, Setnle, Cmovo, Cmovno, Cmovb, Cmovc, Cmovnae, Cmovae, Cmovnb, Cmovnc, Cmove, Cmovz, Cmovne, Cmovnz, Cmovbe, Cmovna, Cmova, Cmovnbe, Cmovs, Cmovns, Cmovp, Cmovpe, Cmovnp, Cmovpo, Cmovl, Cmovnge, Cmovge, Cmovnl, Cmovle, Cmovng, Cmovg, Cmovnle, 
}

pub struct Tokenizer {
    content: Vec<char>,
    index: usize,

    line: usize,
    col: usize,
}

impl Tokenizer {
    pub fn new(string: String) -> Self {
        Self {
            content: string.chars().collect(),
            index: 0,

            line: 1,
            col: 1,
        }
    }

    fn peek(&self, str: &str) -> bool {
        let start = self.index;
        let end = start + str.chars().count();

        if end > self.content.len() {
            return false;
        }
        let slice: String = self.content[start..end]
            .iter()
            .map(|c| c.to_string())
            .collect();

        slice == str[..]
    }

    fn is_whitespace(&self) -> bool {
        self.peek(" ") || self.peek("\t")
    }

    fn is_line_end(&self) -> bool {
        self.peek("\n") || self.peek("\r")
    }

    fn is_punct(&self) -> bool {
        self.peek(",")
            || self.peek(":")
            || self.peek("@")
            || self.peek("*")
            || self.peek("#")
            || self.peek("+")
            || self.peek("-")
            || self.peek("%")
            || self.peek("[")
            || self.peek("]")
            || self.peek("(")
            || self.peek(")")
    }

    fn is_name_start(&self) -> bool {
        let chr = self.content[self.index];
        self.peek("_") || self.peek(".") || self.peek("$") || chr.is_ascii_alphabetic()
    }

    fn is_name_rest(&self) -> bool {
        let chr = self.content[self.index];
        self.peek("_") || self.peek(".") || self.peek("$") || chr.is_ascii_alphanumeric()
    }

    fn is_mnemonic(&self) -> bool {
        let mut candidate = Vec::new();
        for mnemonic in MNEMONICS {
            if self.peek(mnemonic) {
                candidate.push(mnemonic);
            }
        }

        !candidate.is_empty()
    }

    fn is_register(&self) -> bool {
        let mut candidate = Vec::new();
        for register in REGISTERS {
            if self.peek(register) {
                candidate.push(register);
            }
        }

        !candidate.is_empty()
    }

    fn is_directive(&self) -> bool {
        let mut candidate = Vec::new();
        for directive in DIRECTIVES {
            if self.peek(directive) {
                candidate.push(directive);
            }
        }

        !candidate.is_empty()
    }

    fn is_num_literal(&self) -> bool {
        let chr = self.content[self.index];
        chr.is_ascii_digit()
            || self.peek("0x")
            || self.peek("0X")
            || self.peek("0b")
            || self.peek("0B")
    }

    fn is_num_rest(&self) -> bool {
        let chr = self.content[self.index];
        self.peek("x")
            || self.peek("X")
            || self.peek("a")
            || self.peek("b")
            || self.peek("c")
            || self.peek("d")
            || self.peek("e")
            || self.peek("f")
            || self.peek("A")
            || self.peek("B")
            || self.peek("C")
            || self.peek("D")
            || self.peek("E")
            || self.peek("F")
            || self.peek(".")
            || chr.is_ascii_digit()
    }

    fn consume_once(&mut self) -> char {
        let out = self.content[self.index];
        self.index += 1;
        out
    }

    fn consume_whitespace(&mut self) -> usize {
        let mut count = 0;
        while self.index < self.content.len() && self.is_whitespace() {
            self.index += 1;
            count += 1;
        }
        count
    }

    fn consume_line_end(&mut self) -> usize {
        self.line += 1;
        self.col = 1;
        if self.peek("\r\n") {
            self.index += 2;
            2
        } else {
            self.index += 1;
            1
        }
    }

    fn consume_name(&mut self) -> String {
        let start = self.index;
        while self.index < self.content.len() && self.is_name_rest() {
            self.index += 1;
        }

        self.content[start..self.index]
            .iter()
            .collect()
    }

    fn consume_int(&mut self) -> String {
        let start = self.index;
        while self.index < self.content.len() && self.is_num_rest() {
            self.index += 1;
        }

        self.content[start..self.index]
            .iter()
            .collect()
    }

    fn consume_mnemonic(&mut self) -> (usize, Mnemonic) {
        let mut candidate = Vec::new();
        for mnemonic in MNEMONICS {
            if self.peek(mnemonic) {
                candidate.push(mnemonic);
            }
        }
        let one = candidate
            .iter()
            .max_by_key(|c| c.len())
            .unwrap();

        self.index += one.len();

        (one.len(), Mnemonic::from_str(one).unwrap())
    }

    fn consume_register(&mut self) -> (usize, Register) {
        let mut candidate = Vec::new();
        for register in REGISTERS {
            if self.peek(register) {
                candidate.push(register);
            }
        }
        let one = candidate
            .iter()
            .max_by_key(|c| c.len())
            .unwrap();

        self.index += one.len();

        if *one == "st(0)" {
            (one.len(), Register::St0)
        } else if *one == "st(1)" {
            (one.len(), Register::St1)
        } else if *one == "st(2)" {
            (one.len(), Register::St2)
        } else if *one == "st(3)" {
            (one.len(), Register::St3)
        } else if *one == "st(4)" {
            (one.len(), Register::St4)
        } else if *one == "st(5)" {
            (one.len(), Register::St5)
        } else if *one == "st(6)" {
            (one.len(), Register::St6)
        } else if *one == "st(7)" {
            (one.len(), Register::St7)
        } else {
            (one.len(), Register::from_str(one).unwrap())
        }
    }

    fn consume_directive(&mut self) -> (usize, Directive) {
        let mut candidate = Vec::new();
        for directive in DIRECTIVES {
            if self.peek(directive) {
                candidate.push(directive);
            }
        }
        let one = candidate
            .iter()
            .max_by_key(|c| c.len())
            .unwrap();

        self.index += one.len();

        (one.len(), Directive::from_str(&one[1..]).unwrap())
    }

    fn consume_quote(&mut self) -> String {
        let start = self.index;
        while self.index < self.content.len() {
            self.index += 1;
            if self.peek("\"") && self.content[self.index - 1] != '\\' {
                self.index += 1;
                break;
            }
        }
        self.content[start..self.index]
            .iter()
            .collect()
    }

    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut out: Vec<Token> = Vec::new();

        while self.index < self.content.len() {
            // println!("{}:{}", self.line, self.col);

            if self.col == 1 && self.peek("#") {
                while !self.is_line_end() {
                    self.index += 1
                }
                self.consume_line_end();
                continue;
            }

            if self.is_whitespace() {
                let len = self.consume_whitespace();
                out.push(Token {
                    t_type: TokenType::WhiteSpace,
                    line: self.line,
                    col: self.col,
                    len,
                });
                self.col += len;
            } else if self.is_line_end() {
                let len = self.consume_line_end();
                out.push(Token {
                    t_type: TokenType::LineEnd,
                    line: self.line - 1,
                    col: self.col,
                    len,
                });
            } else if self.peek(".intel_syntax") {
                let len = ".intel_syntax".len();
                out.push(Token {
                    t_type: TokenType::IntelSyntax,
                    line: self.line,
                    col: self.col,
                    len,
                });
                self.index += len;
                self.col += len;
            } else if self.peek("noprefix") {
                let len = "noprefix".len();
                out.push(Token {
                    t_type: TokenType::Noprefix,
                    line: self.line,
                    col: self.col,
                    len,
                });
                self.index += len;
                self.col += len;
            } else if self.peek("rep") {
                let len = "rep".len();
                out.push(Token {
                    t_type: TokenType::Rep,
                    line: self.line,
                    col: self.col,
                    len,
                });
                self.index += len;
                self.col += len;
            } else if self.peek("movsb") {
                let len = "movsb".len();
                out.push(Token {
                    t_type: TokenType::Movsb,
                    line: self.line,
                    col: self.col,
                    len,
                });
                self.index += len;
                self.col += len;
            } else if self.peek("OFFSET") {
                let len = "OFFSET".len();
                out.push(Token {
                    t_type: TokenType::Offset,
                    line: self.line,
                    col: self.col,
                    len,
                });
                self.index += len;
                self.col += len;
            } else if self.peek("FLAT") {
                let len = "FLAT".len();
                out.push(Token {
                    t_type: TokenType::Flat,
                    line: self.line,
                    col: self.col,
                    len,
                });
                self.index += len;
                self.col += len;
            } else if self.peek("BYTE") {
                let len = "BYTE".len();
                out.push(Token {
                    t_type: TokenType::Size(Size::Byte),
                    line: self.line,
                    col: self.col,
                    len,
                });
                self.index += len;
                self.col += len;
            } else if self.peek("WORD") {
                let len = "WORD".len();
                out.push(Token {
                    t_type: TokenType::Size(Size::Word),
                    line: self.line,
                    col: self.col,
                    len,
                });
                self.index += len;
                self.col += len;
            } else if self.peek("DWORD") {
                let len = "DWORD".len();
                out.push(Token {
                    t_type: TokenType::Size(Size::Dword),
                    line: self.line,
                    col: self.col,
                    len,
                });
                self.index += len;
                self.col += len;
            } else if self.peek("QWORD") {
                let len = "QWORD".len();
                out.push(Token {
                    t_type: TokenType::Size(Size::Qword),
                    line: self.line,
                    col: self.col,
                    len,
                });
                self.index += len;
                self.col += len;
            } else if self.peek("XMMWORD") {
                let len = "XMMWORD".len();
                out.push(Token {
                    t_type: TokenType::Size(Size::XmmWord),
                    line: self.line,
                    col: self.col,
                    len,
                });
                self.index += len;
                self.col += len;
            } else if self.peek("TBYTE") {
                let len = "TBYTE".len();
                out.push(Token {
                    t_type: TokenType::Size(Size::TByte),
                    line: self.line,
                    col: self.col,
                    len,
                });
                self.index += len;
                self.col += len;
            } else if self.peek("PTR") {
                let len = "PTR".len();
                out.push(Token {
                    t_type: TokenType::Ptr,
                    line: self.line,
                    col: self.col,
                    len,
                });
                self.index += len;
                self.col += len;
            } else if self.peek("PLT") {
                let len = "PLT".len();
                out.push(Token {
                    t_type: TokenType::Plt,
                    line: self.line,
                    col: self.col,
                    len,
                });
                self.index += len;
                self.col += len;
            } else if self.peek("GOTPCREL") {
                let len = "GOTPCREL".len();
                out.push(Token {
                    t_type: TokenType::Gotpcrel,
                    line: self.line,
                    col: self.col,
                    len,
                });
                self.index += len;
                self.col += len;
            } else if self.peek("tpoff") {
                let len = "tpoff".len();
                out.push(Token {
                    t_type: TokenType::Tpoff,
                    line: self.line,
                    col: self.col,
                    len,
                });
                self.index += len;
                self.col += len;
            } else if self.peek("gottpoff") {
                let len = "gottpoff".len();
                out.push(Token {
                    t_type: TokenType::Gottpoff,
                    line: self.line,
                    col: self.col,
                    len,
                });
                self.index += len;
                self.col += len;
            } else if self.peek("fs") {
                let len = "fs".len();
                out.push(Token {
                    t_type: TokenType::Fs,
                    line: self.line,
                    col: self.col,
                    len,
                });
                self.index += len;
                self.col += len;
            }
            // else if self.is_register() {
            //     let (len, reg) = self.consume_register();
            //     out.push(Token {
            //         t_type: TokenType::Register(reg),
            //         line: self.line,
            //         col: self.col,
            //         len,
            //     });
            //     self.col += len;
            // } else if self.is_mnemonic() {
            //     let (len, mne) = self.consume_mnemonic();
            //     out.push(Token {
            //         t_type: TokenType::Mnemonic(mne),
            //         line: self.line,
            //         col: self.col,
            //         len,
            //     });
            //     self.col += len;
            // } else if self.is_directive() {
            //     let (len, dir) = self.consume_directive();
            //     out.push(Token {
            //         t_type: TokenType::Directive(dir),
            //         line: self.line,
            //         col: self.col,
            //         len,
            //     });
            //     self.col += len;
            // }
            else if self.is_punct() {
                let punc = self.consume_once();
                let t_type = match punc {
                    ',' => TokenType::Comma,
                    ':' => TokenType::Colon,
                    '@' => TokenType::At,
                    '*' => TokenType::Asterisk,
                    '#' => TokenType::Hash,
                    '+' => TokenType::Plus,
                    '-' => TokenType::Minus,
                    '%' => TokenType::Percent,
                    '[' => TokenType::BracketOpen,
                    ']' => TokenType::BracketClose,
                    '(' => TokenType::ParentOpen,
                    ')' => TokenType::ParentClose,
                    c => TokenType::Unknown(c),
                };
                out.push(Token {
                    t_type,
                    line: self.line,
                    col: self.col,
                    len: 1,
                });
                self.col += 1;
            } else if self.is_name_start() {
                let name = self.consume_name();
                let len = name.len();

                if DIRECTIVES.contains(&&name[..]) {
                    let d = Directive::from_str(&name[1..]).unwrap();
                    out.push(Token {
                        t_type: TokenType::Directive(d),
                        line: self.line,
                        col: self.col,
                        len,
                    });
                } else if MNEMONICS.contains(&&name[..]) {
                    let m = Mnemonic::from_str(&name[..]).unwrap();
                    out.push(Token {
                        t_type: TokenType::Mnemonic(m),
                        line: self.line,
                        col: self.col,
                        len,
                    });
                } else if REGISTERS.contains(&&name[..]) {
                    let r = match name {
                        n if n == "st(0)" => Register::St0,
                        n if n == "st(1)" => Register::St1,
                        n if n == "st(2)" => Register::St2,
                        n if n == "st(3)" => Register::St3,
                        n if n == "st(4)" => Register::St4,
                        n if n == "st(5)" => Register::St5,
                        n if n == "st(6)" => Register::St6,
                        n if n == "st(7)" => Register::St7,
                        n => Register::from_str(&n[..]).unwrap(),
                    };
                    out.push(Token {
                        t_type: TokenType::Register(r),
                        line: self.line,
                        col: self.col,
                        len,
                    });
                } else {
                    out.push(Token {
                        t_type: TokenType::Name(name),
                        line: self.line,
                        col: self.col,
                        len,
                    });
                }
                self.col += len;
            } else if self.is_num_literal() {
                let int = self.consume_int();
                let len = int.len();
                out.push(Token {
                    t_type: TokenType::Num(int),
                    line: self.line,
                    col: self.col,
                    len,
                });
                self.col += len;
            } else if self.peek("'") {
                self.index += 1;
                let chr = self.consume_once();
                out.push(Token {
                    t_type: TokenType::Char(chr),
                    line: self.line,
                    col: self.col,
                    len: 1,
                });
                self.col += 1;
            } else if self.peek("\"") {
                let quote = self.consume_quote();
                let len = quote.len();
                out.push(Token {
                    t_type: TokenType::Quote(quote),
                    line: self.line,
                    col: self.col,
                    len,
                });
                self.col += len;
            } else {
                let chr = self.content[self.index];
                self.index += 1;
                out.push(Token {
                    t_type: TokenType::Unknown(chr),
                    line: self.line,
                    col: self.col,
                    len: 1,
                });
                self.col += 1;
            }
        }

        out
    }
}
