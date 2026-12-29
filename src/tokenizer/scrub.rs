use crate::error;

#[derive(Debug, PartialEq)]
pub struct Statement {
    content: Vec<Chunk>,
}

#[derive(Debug, PartialEq)]
pub struct Chunk {
    chunk_type: ChunkType,
    line: usize,
    col: usize,
}

#[derive(Debug, PartialEq)]
pub enum ChunkType {
    Chunk(String),
    String(String),
    LE,
    WS,
}

#[derive(Debug, PartialEq)]
pub struct Scrub {
    original: Vec<char>,

    index: usize,

    line: usize,
    col: usize,

    line_acc: usize,
}

impl Scrub {
    pub fn from(string: String) -> Self {
        Self {
            original: string.chars().collect(),
            index: 0,
            line: 1,
            col: 1,
            line_acc: 0,
        }
    }

    fn peek(&self, displacement: isize) -> char {
        *self
            .original
            .get(
                self.index
                    .saturating_add_signed(displacement),
            )
            .unwrap_or(&'\0')
    }

    fn advance(&mut self, displacement: isize) {
        self.index = self
            .index
            .saturating_add_signed(displacement);
        self.col = self
            .col
            .saturating_add_signed(displacement)
    }

    fn starts_with(&self, slice: &[char]) -> bool {
        if self.index + slice.len() > self.original.len() {
            false
        } else {
            let original = &self.original[self.index..self.index + slice.len()];

            original == slice
        }
    }

    fn copy_line(&self) -> String {
        let mut displacemet = 0;
        let mut out = String::new();
        while self.peek(displacemet) != '\n' {
            out.push(self.peek(displacemet));
            displacemet += 1;
        }
        out
    }

    fn is_whitespace(&self, displacement: isize) -> bool {
        self.peek(displacement) == ' '
            || self.peek(displacement) == '\t'
            || self.peek(displacement) == '\r'
    }

    fn is_valid_cpp_line_marker(&self, string: &str) -> bool {
        let mut index = 0;
        if string.chars().nth(index) == Some('#') {
            while matches!(string.chars().nth(index), Some(' ' | '\t' | '\r')) {
                index += 1;
            }
            if matches!(string.chars().nth(index), Some('0'..='9')) {
                while matches!(string.chars().nth(index), Some('0'..='9')) {
                    index += 1;
                }
                while matches!(string.chars().nth(index), Some(' ' | '\t' | '\r')) {
                    index += 1;
                }
                if string.chars().nth(index) == Some('"') {
                    index += 1;
                    loop {
                        match string.chars().nth(index) {
                            Some('\\') => {
                                index += 2;
                            }
                            Some('"') => {
                                index += 1;
                                break;
                            }
                            Some('\n') | None => error(self.line, self.col, "'\"' not closed"),
                            Some(_) => {
                                index += 1;
                            }
                        }
                    }
                    while matches!(string.chars().nth(index), Some(' ' | '\t' | '\r')) {
                        index += 1;
                    }

                    let start = index;
                    while let Some(chr) = string.chars().nth(index)
                        && chr != '\n'
                        && chr != ';'
                    {
                        index += 1;
                    }

                    let candidiate: Vec<&str> = string[start..index]
                        .split(" ")
                        .collect();

                    if candidiate
                        .iter()
                        .filter(|str| **str != "1" && **str != "2" && **str != "3" && **str != "4")
                        .count()
                        > 0
                    {
                        error(self.line, self.col, "invalid cpp line maker");
                    } else {
                        if candidiate.contains(&"1") && candidiate.contains(&"2") {
                            error(self.line, self.col, "invalid cpp line maker");
                        } else {
                            true
                        }
                    }
                } else {
                    false
                }
            } else {
                false
            }
        } else {
            false
        }
    }

    fn consume_string(&mut self) -> String {
        let mut out = String::new();
        out.push(self.peek(0));
        self.advance(1);
        loop {
            match self.peek(0) {
                '\\' => {
                    out.push(self.peek(0));
                    out.push(self.peek(1));
                    self.advance(2);
                }
                '"' => {
                    out.push('#');
                    self.advance(1);
                    break;
                }
                '\n' => error(self.line, self.col, "'\"' not closed"),
                ch => {
                    out.push(ch);
                    self.advance(1);
                }
            }
        }
        out
    }

    fn consume_white_space(&mut self) -> String {
        let mut count = 0;
        while matches!(self.peek(0), ' ' | '\t' | '\r') {
            self.advance(1);
            count += 1;
        }
        if count == 0 {
            "".to_string()
        } else {
            " ".to_string()
        }
    }

    fn consume_decimal_digit(&mut self) -> String {
        let mut out = String::new();
        while self.peek(0).is_ascii_digit() {
            out.push(self.peek(0));
            self.advance(1);
        }
        out
    }

    fn consume_cpp_line_marker(&mut self) -> String {
        let mut out = String::from(".linefile");
        self.advance(1);

        self.consume_white_space();
        out.push(' ');

        out += &self.consume_decimal_digit();

        self.consume_white_space();

        out += &self.consume_string();

        let mut nums = String::new();
        while !matches!(self.peek(0), '\n' | ';') {
            nums.push(self.peek(0));
            self.advance(1);
        }

        let nums: Vec<&str> = nums.split(" ").collect();
        for num in nums {
            out += num;
            out.push(' ');
        }

        let out = out.trim();

        out.to_string()
    }

    fn advance_block_comment(&mut self) {
        while self.starts_with(&['*', '/']) {
            if self.peek(0) == '\0' {
                error(self.line, self.col, "block comment not closed");
            }
            if self.peek(0) == '\n' {
                self.line_acc += 1;
            }
            self.advance(1);
        }
        self.advance(2);
    }

    pub fn gen_chunks(&mut self) -> Vec<Chunk> {
        let mut out = Vec::new();
        let mut str = String::new();
        let mut first_word = true;

        while self.peek(0) != '\0' {
            if self.starts_with(&['/', '*']) {
                let col = self.col;
                self.advance_block_comment();
                out.push(Chunk {
                    chunk_type: ChunkType::WS,
                    line: self.line,
                    col,
                });
                first_word = false;
            } else if self.starts_with(&['#']) && self.col == 1 {
                let line_copy = self.copy_line();
                if self.is_valid_cpp_line_marker(&line_copy) && self.line != 1 {
                    let col = self.col;
                    out.push(Chunk {
                        chunk_type: ChunkType::Chunk(self.consume_cpp_line_marker()),
                        line: self.line,
                        col,
                    });
                } else {
                    while matches!(self.peek(0), '\n' | ';') {
                        self.advance(1);
                    }
                }
                first_word = false;
            } else if  {
                
            }
        }

        out
    }

    pub fn scrub(&mut self) -> Vec<Statement> {
        let source_line = self.gen_chunks();

        println!("{:#?}", source_line);

        todo!()
    }
}
