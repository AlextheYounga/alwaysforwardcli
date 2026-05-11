use std::env::{current_dir, temp_dir};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, id};

fn bin_path() -> PathBuf {
    let mut path = match current_dir() {
        Ok(path) => path,
        Err(_) => PathBuf::from("."),
    };
    path.push("target");
    path.push("debug");
    path.push("alwaysforward");
    path
}

#[test]
fn init_creates_config_database_and_gitignore() {
    let temp_dir = temp_dir().join(format!("alwaysforward-test-{}", id()));
    if temp_dir.exists() {
        let _ = fs::remove_dir_all(&temp_dir);
    }
    let _ = fs::create_dir_all(&temp_dir);

    let output_result = Command::new(bin_path()).arg("init").env("ALWAYSFORWARD_HOME", &temp_dir).output();
    assert!(output_result.is_ok());
    if let Ok(output) = output_result {
        assert!(output.status.success(), "init failed: {output:?}");
    }
    assert!(temp_dir.join("alwaysforward.db").exists());
    assert!(temp_dir.join(".gitignore").exists());

    let _ = fs::remove_dir_all(&temp_dir);
}
