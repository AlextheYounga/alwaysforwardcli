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
fn goal_add_requires_success_criteria() {
    let home = new_home("criteria-goal");
    let output_result = run(&home, &["goals", "add", "--title", "goal"]);
    assert!(output_result.is_ok());
    if let Ok(output) = output_result {
        assert!(!output.status.success());
    }
    let _ = fs::remove_dir_all(home);
}

#[test]
fn burn_add_requires_success_criteria() {
    let home = new_home("criteria-burn");
    let output_result = run(&home, &["burns", "add", "--title", "burn"]);
    assert!(output_result.is_ok());
    if let Ok(output) = output_result {
        assert!(!output.status.success());
    }
    let _ = fs::remove_dir_all(home);
}

#[test]
fn idea_add_does_not_require_success_criteria() {
    let home = new_home("criteria-idea");
    let output_result = run(&home, &["ideas", "add", "--title", "idea"]);
    assert!(output_result.is_ok());
    if let Ok(output) = output_result {
        assert!(output.status.success());
    }
    let _ = fs::remove_dir_all(home);
}
