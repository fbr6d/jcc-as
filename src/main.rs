mod consts;
mod parser;
mod token;

use crate::parser::*;
use crate::token::*;
use std::fs;

fn error(line: usize, col: usize, str: &str) {
    eprintln!("{line}:{col} {str}");
    std::process::exit(1);
}

fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/asm");
    let original = fs::read_to_string(dir.join("quotes.s")).unwrap();

    let mut tokenizer = Tokenizer::new(original);

    let tokens = tokenizer.tokenize();

    // for token in &tokens {
    //     // if let TokenType::Quote(s) = token.t_type {
    //     //     println!("{s}");
    //     // }
    //     println!("{:?}", token.t_type);
    // }

    // println!("{:#?}", tokens);

    let mut parser = Parser::new(tokens);
    let lines = parser.parse();

    // println!("{:#?}", lines);
}
