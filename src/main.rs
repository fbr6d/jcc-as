use std::fs;

fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/asm");
    let original = fs::read_to_string(dir.join("all.s")).unwrap();

    println!("{}", original);
}
