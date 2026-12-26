use std::process::Command;

fn run(tag: &str, line: &str) -> bool {
    let f = std::env::temp_dir().join(format!("jcc_as_{tag}.s"));
    std::fs::write(&f, format!("{line}\n")).unwrap();
    Command::new(env!("CARGO_BIN_EXE_jcc-as"))
        .arg(&f)
        .output()
        .unwrap()
        .status
        .success()
}

fn cases(name: &str) -> Vec<String> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/cases")
        .join(name);
    std::fs::read_to_string(p)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

#[test]
fn ok_lines() {
    for l in cases("ok.s") {
        assert!(run("ok", &l), "받아야 하는데 거부: {l}");
    }
}

#[test]
fn bad_lines() {
    for l in cases("bad.s") {
        assert!(!run("bad", &l), "거부해야 하는데 받음: {l}");
    }
}
