mod tokenizer;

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
            dir.join("in.text")
                .to_string_lossy()
                .into_owned()
        });
    init_source(&path);

    let original = get_source().to_string();

    let _tokenizer = tokenizer::Tokenizer::from(original);

    Ok(())
}
