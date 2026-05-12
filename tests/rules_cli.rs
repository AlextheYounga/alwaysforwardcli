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

fn assert_success(output_result: Result<Output, IoError>) -> Option<Output> {
    if let Ok(output) = output_result {
        assert!(output.status.success());
        return Some(output);
    }
    assert!(output_result.is_ok());
    None
}

#[test]
fn goal_due_date_over_90_days_fails() {
    let home = new_home("goal-due");
    let output_result =
        run(&home, &["goals", "add", "--title", "Too far", "--success-criteria", "done", "--due", "2099-01-01"]);
    assert!(output_result.is_ok());
    if let Ok(output) = output_result {
        assert!(!output.status.success());
    }
    let _ = fs::remove_dir_all(home);
}

#[test]
fn milestone_without_goal_fails() {
    let home = new_home("ms-goal");
    let output_result = run(
        &home,
        &[
            "milestones",
            "add",
            "--goal-id",
            "01JTESTNOTREALID0000000000",
            "--title",
            "ms",
            "--success-criteria",
            "done",
        ],
    );
    assert!(output_result.is_ok());
    if let Ok(output) = output_result {
        assert!(!output.status.success());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("goal_id does not exist"));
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
    let output_result = run(&home, &["goals", "add", "--title", "g4", "--success-criteria", "done"]);
    assert!(output_result.is_ok());
    if let Ok(output) = output_result {
        assert!(!output.status.success());
    }
    let _ = fs::remove_dir_all(home);
}

#[test]
fn activating_completed_goal_when_three_active_fails() {
    let home = new_home("goal-activate-limit");

    for title in ["g1", "g2", "g3"] {
        let _ = assert_success(run(&home, &["goals", "add", "--title", title, "--success-criteria", "done"]));
    }

    let mut goal_id = String::new();
    if let Some(output) = assert_success(run(&home, &["goals", "list"])) {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Some(id) = stdout
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty() && !line.starts_with("id "))
            .and_then(|line| line.split_whitespace().next())
        {
            goal_id = id.to_string();
        }
    }
    assert!(!goal_id.is_empty());

    let _ = assert_success(run(&home, &["goals", "complete", "--id", &goal_id]));

    let _ = assert_success(run(&home, &["goals", "add", "--title", "g4", "--success-criteria", "done"]));

    let activate_result = run(&home, &["goals", "update", "--id", &goal_id, "--status", "ACTIVE"]);
    assert!(activate_result.is_ok());
    if let Ok(output) = activate_result {
        assert!(!output.status.success());
    }

    let _ = fs::remove_dir_all(home);
}
