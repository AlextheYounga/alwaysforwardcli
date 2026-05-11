use std::env::{current_dir, temp_dir};
use std::fs;
use std::io::Error as IoError;
use std::path::PathBuf;
use std::process::{Command, Output, id};

fn bin_path() -> PathBuf {
    let mut path = match current_dir() {
        Ok(current_dir) => current_dir,
        Err(_) => PathBuf::from("."),
    };
    path.push("target");
    path.push("debug");
    path.push("alwaysforward");
    path
}

fn new_home(name: &str) -> PathBuf {
    let dir = temp_dir().join(format!("alwaysforward-{name}-{}", id()));
    let _ = fs::remove_dir_all(&dir);
    let _ = fs::create_dir_all(&dir);
    dir
}

fn run(home: &PathBuf, args: &[&str]) -> Result<Output, IoError> {
    Command::new(bin_path()).args(args).env("ALWAYSFORWARD_HOME", home).output()
}

#[test]
fn settings_set_then_list_shows_key() {
    let home = new_home("settings");

    let set_result = run(&home, &["settings", "set", "--key", "editor", "--value", "nvim", "--type", "string"]);
    assert!(set_result.is_ok());
    if let Ok(set_output) = set_result {
        assert!(set_output.status.success());
    }

    let list_result = run(&home, &["settings", "list"]);
    assert!(list_result.is_ok());
    if let Ok(list_output) = list_result {
        assert!(list_output.status.success());
        let stdout = String::from_utf8_lossy(&list_output.stdout);
        assert!(stdout.contains("editor"));
        assert!(stdout.contains("nvim"));
    }

    let _ = fs::remove_dir_all(home);
}
