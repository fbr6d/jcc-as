mod assembler;
mod consts;
mod expression;
mod lexer;
mod names;
mod parser;
mod tokenizer;

use std::process::exit;
use std::sync::OnceLock;
use std::{fs, io};

static SOURCE_TEXT: OnceLock<String> = OnceLock::new();

fn init_source(path: &str) {
    let content = fs::read_to_string(path).expect("jcc-as: cannot read file");

    SOURCE_TEXT
        .set(content)
        .unwrap();
}

fn get_source() -> &'static str {
    SOURCE_TEXT.get().unwrap()
}

fn error(line: usize, col: usize, str: &str) -> ! {
    let padding = " ".repeat(col - 1);

    eprintln!("{line}:{col} {str}");
    eprintln!(
        "{}",
        get_source()
            .to_string()
            .replace("\r\n", "\n")
            .split("\n")
            .nth(line - 1)
            .unwrap()
    );
    eprintln!("{padding}^");

    std::process::exit(1);
}

fn default_error(str: &str, exit_code: i32) -> ! {
    eprintln!("{str}");

    std::process::exit(exit_code);
}

fn main() -> io::Result<()> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| {
            dir.join("in.s")
                .to_string_lossy()
                .into_owned()
        });
    init_source(&path);

    let original = get_source().to_string();

    let mut tokenizer = tokenizer::Tokenizer::new(original);

    let lexemes = tokenizer.tokenize();

    // for lexeme in &lexemes {
    //     println!("{:04}:{:03}    {}", lexeme.line, lexeme.col, lexeme.rawkind);
    // }
    //
    // println!();

    let mut lexer = lexer::Lexer::from(lexemes);
    let tokens = lexer.lex();

    // for token in &tokens {
    //     println!(
    //         "{:04}:{:03}    {:?}",
    //         token.line, token.col, token.token_type
    //     );
    // }
    // println!();
    //
    let mut parser = parser::Parser::from(tokens);
    let lines = parser.parse();

    // println!("{:#?}", lines);
    //
    // println!();

    // parser::Parser::render(lines);

    let mut assembler = assembler::Assembler::from(lines);
    let stream = assembler.handle_line();
    fs::write("out.o", stream)
}
