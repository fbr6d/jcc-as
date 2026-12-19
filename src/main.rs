mod consts;
mod token;

use crate::token::*;
use std::fs;

fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/asm");
    let original = fs::read_to_string(dir.join("quotes.s")).unwrap();

    let mut tokenizer = Tokenizer::new(original);

    let tokens = tokenizer.tokenize();

    // for token in tokens {
    //     // if let TokenType::Quote(s) = token.t_type {
    //     //     println!("{s}");
    //     // }
    //     println!("{:?}", token.t_type);
    // }
    //
    println!("{:#?}", tokens);
}
