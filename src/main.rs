mod consts;
mod tokenizer;
use std::fs;

fn error(line: usize, col: usize, str: &str) {
    eprintln!("{line}:{col} {str}");
    std::process::exit(1);
}

fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/asm");
    let original = fs::read_to_string(dir.join("quotes.s")).unwrap();

    let mut tokenizer = tokenizer::Tokenizer::new(original);

    let lexemes = tokenizer.tokenize();

    for lexeme in lexemes {
        println!("{}:{}    {:?}", lexeme.line, lexeme.col, lexeme.chunk);
    }
}
