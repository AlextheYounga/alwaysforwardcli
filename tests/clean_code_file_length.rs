use std::fs;
use std::path::Path;

#[test]
fn main_rs_stays_under_400_lines() {
    let main_rs_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/main.rs");
    let content = fs::read_to_string(main_rs_path).expect("main.rs should be readable");
    let line_count = content.lines().count();

    assert!(line_count <= 400, "src/main.rs has {line_count} lines and must stay at or below 400");
}
