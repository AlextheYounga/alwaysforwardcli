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
fn goal_due_date_over_90_days_fails() {
    let home = new_home("goal-due");
    let output_result = run(&home, &["goals", "add", "--title", "Too far", "--due", "2099-01-01"]);
    assert!(output_result.is_ok());
    if let Ok(output) = output_result {
        assert!(!output.status.success());
    }
    let _ = fs::remove_dir_all(home);
}

#[test]
fn milestone_without_goal_fails() {
    let home = new_home("ms-goal");
    let output_result = run(&home, &["milestones", "add", "--goal-id", "01JTESTNOTREALID0000000000", "--title", "ms"]);
    assert!(output_result.is_ok());
    if let Ok(output) = output_result {
        assert!(!output.status.success());
    }
    let _ = fs::remove_dir_all(home);
}

#[test]
fn fourth_active_goal_fails() {
    let home = new_home("goal-limit");
    for title in ["g1", "g2", "g3"] {
        let output_result = run(&home, &["goals", "add", "--title", title, "--success-criteria", "done"]);
        assert!(output_result.is_ok());
        if let Ok(output) = output_result {
            assert!(output.status.success());
        }
    }
    let output_result = run(&home, &["goals", "add", "--title", "g4"]);
    assert!(output_result.is_ok());
    if let Ok(output) = output_result {
        assert!(!output.status.success());
    }
    let _ = fs::remove_dir_all(home);
}
