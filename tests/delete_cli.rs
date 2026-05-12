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

fn first_id_from_list(output: &Output) -> Option<String> {
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with("id "))
        .and_then(|line| line.split_whitespace().next())
        .map(str::to_string)
}

fn assert_success(output_result: Result<Output, IoError>) -> Option<Output> {
    if let Ok(output) = output_result {
        assert!(output.status.success());
        return Some(output);
    }
    assert!(output_result.is_ok());
    None
}

#[test]
fn goals_delete_removes_row() {
    let home = new_home("delete-goal");

    let _ = assert_success(run(&home, &["goals", "add", "--title", "goal", "--success-criteria", "done"]));

    let mut goal_id = String::new();
    if let Some(list_output) = assert_success(run(&home, &["goals", "list"]))
        && let Some(id_value) = first_id_from_list(&list_output)
    {
        goal_id = id_value;
    }
    assert!(!goal_id.is_empty());

    let _ = assert_success(run(&home, &["goals", "delete", "--id", &goal_id]));

    if let Some(after_output) = assert_success(run(&home, &["goals", "list"])) {
        let stdout = String::from_utf8_lossy(&after_output.stdout);
        assert!(!stdout.contains(&goal_id));
    }

    let _ = fs::remove_dir_all(home);
}
