use std::fs;

fn main() {
    let original =
        fs::read_to_string("/home/leejaeik/Projects/jcc/jcc-as/tests/asm/all.s").unwrap();

    println!("{}", original);
}
