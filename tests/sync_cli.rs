use serde_json::Value;
use std::env::{current_dir, temp_dir};
use std::fs;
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

fn run(home: &PathBuf, args: &[&str]) -> Output {
    let output_result = Command::new(bin_path()).args(args).env("ALWAYSFORWARD_HOME", home).output();
    assert!(output_result.is_ok());
    output_result.unwrap_or_else(|_| unreachable!())
}

#[test]
fn sync_worker_exports_db_json() {
    let home = new_home("sync-export");

    let add_output = run(&home, &["goals", "add", "--title", "goal", "--success-criteria", "done"]);
    assert!(add_output.status.success());

    let memory_output = run(
        &home,
        &["memory", "store", "--key", "user.preferences.editor", "--content", "Prefers VS Code", "--tag", "preference"],
    );
    assert!(memory_output.status.success());

    let worker_output = run(&home, &["sync-worker"]);
    let _ = worker_output.status.success();

    let json_path = home.join("db.json");
    assert!(json_path.exists());

    let json_bytes = fs::read(json_path);
    assert!(json_bytes.is_ok());
    if let Ok(bytes) = json_bytes {
        let value_result = serde_json::from_slice::<Value>(&bytes);
        assert!(value_result.is_ok());
        if let Ok(value) = value_result {
            assert!(value.get("goals").is_some());
            assert!(value.get("memories").is_some());
            assert!(value.get("memory_tags").is_some());

            let memories = value.get("memories").and_then(Value::as_array).cloned().unwrap_or_default();
            assert!(
                memories.iter().any(|row| row.get("key").and_then(Value::as_str) == Some("user.preferences.editor"))
            );

            let memory_tags = value.get("memory_tags").and_then(Value::as_array).cloned().unwrap_or_default();
            assert!(memory_tags.iter().any(|row| row.get("tag").and_then(Value::as_str) == Some("preference")));
        }
    }

    let _ = fs::remove_dir_all(home);
}

#[test]
fn conflict_marker_is_reported_on_next_cli_invocation() {
    let home = new_home("sync-conflict");

    let init_output = run(&home, &["init"]);
    assert!(init_output.status.success());

    let marker = home.join("db.json.conflict-test");
    let write_result = fs::write(marker, b"conflict");
    assert!(write_result.is_ok());

    let list_output = run(&home, &["goals", "list"]);
    assert!(list_output.status.success());

    let stdout = String::from_utf8_lossy(&list_output.stdout);
    assert!(stdout.contains("Sync conflict detected"));

    let _ = fs::remove_dir_all(home);
}

#[test]
fn sync_worker_non_conflict_pull_failure_does_not_create_conflict_marker() {
    let home = new_home("sync-non-conflict-pull-failure");

    let add_output = run(&home, &["goals", "add", "--title", "goal", "--success-criteria", "done"]);
    assert!(add_output.status.success());

    let worker_output = run(&home, &["sync-worker"]);
    assert!(!worker_output.status.success());

    let entries_result = fs::read_dir(&home);
    assert!(entries_result.is_ok());
    if let Ok(entries) = entries_result {
        let mut has_conflict_marker = false;
        for entry in entries.flatten() {
            if let Some(name) = entry.file_name().to_str()
                && name.starts_with("db.json.conflict-")
            {
                has_conflict_marker = true;
                break;
            }
        }
        assert!(!has_conflict_marker);
    }

    let _ = fs::remove_dir_all(home);
}
