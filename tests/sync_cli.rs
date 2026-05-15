use serde_json::Value;
use sqlx::{Connection, SqliteConnection, sqlite::SqliteConnectOptions};
use std::env::{current_dir, temp_dir};
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::{Command, Output, id};
use std::str::FromStr;
use tokio::runtime::Runtime;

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

fn open_connection(home: &Path) -> Option<(Runtime, SqliteConnection)> {
    let runtime = Runtime::new();
    assert!(runtime.is_ok());
    if let Ok(runtime) = runtime {
        let db_url = format!("sqlite:{}", home.join("alwaysforward.db").display());
        let options = SqliteConnectOptions::from_str(&db_url);
        assert!(options.is_ok());
        if let Ok(options) = options {
            let connection_result = runtime.block_on(SqliteConnection::connect_with(&options));
            assert!(connection_result.is_ok());
            if let Ok(connection) = connection_result {
                return Some((runtime, connection));
            }
        }
    }
    None
}

fn insert_goal(home: &Path, goal_id: &str, title: &str) {
    if let Some((runtime, mut connection)) = open_connection(home) {
        let result = runtime.block_on(
            sqlx::query(
                "INSERT INTO goals (id,title,description,success_criteria,due_date,completed_date,target_value,target_units,status,priority,notes,created_at,updated_at)
                 VALUES (?1,?2,'','done','2030-01-01',NULL,NULL,NULL,'ACTIVE','MEDIUM','','2030-01-01T00:00:00Z','2030-01-01T00:00:00Z')",
            )
            .bind(goal_id)
            .bind(title)
            .execute(&mut connection),
        );
        assert!(result.is_ok());
    } else {
        panic!("failed to open sqlite connection");
    }
}

fn insert_memory(home: &Path, memory_id: &str, key: &str, content: &str, tag: &str) {
    if let Some((runtime, mut connection)) = open_connection(home) {
        let memory_result = runtime.block_on(
            sqlx::query(
                "INSERT INTO memories (id,key,content,created_at,updated_at)
                 VALUES (?1,?2,?3,'2030-01-01T00:00:00Z','2030-01-01T00:00:00Z')",
            )
            .bind(memory_id)
            .bind(key)
            .bind(content)
            .execute(&mut connection),
        );
        assert!(memory_result.is_ok());

        let tag_result = runtime.block_on(
            sqlx::query("INSERT INTO memory_tags (memory_id,tag) VALUES (?1,?2)")
                .bind(memory_id)
                .bind(tag)
                .execute(&mut connection),
        );
        assert!(tag_result.is_ok());
    } else {
        panic!("failed to open sqlite connection");
    }
}

#[test]
fn sync_push_exports_db_json() {
    let home = new_home("sync-export");
    let init_output = run(&home, &["init"]);
    assert!(init_output.status.success());

    insert_goal(&home, "goal-1", "goal");
    insert_memory(&home, "memory-1", "user.preferences.editor", "Prefers VS Code", "preference");

    let push_output = run(&home, &["push"]);
    assert!(push_output.status.success());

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
fn sync_pull_non_conflict_failure_does_not_create_conflict_marker() {
    let home = new_home("sync-non-conflict-pull-failure");
    let init_output = run(&home, &["init"]);
    assert!(init_output.status.success());

    insert_goal(&home, "goal-2", "goal");

    let pull_output = run(&home, &["pull"]);
    assert!(!pull_output.status.success());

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

#[test]
fn mutating_commands_do_not_auto_sync_without_manual_push() {
    let home = new_home("sync-manual-only");

    let init_output = run(&home, &["init"]);
    assert!(init_output.status.success());

    let add_goal_output = run(
        &home,
        &["goals", "add", "--title", "Manual sync", "--success-criteria", "Works without background worker"],
    );
    assert!(add_goal_output.status.success());

    assert!(!home.join("db.json").exists());

    let push_output = run(&home, &["push"]);
    assert!(push_output.status.success());
    assert!(home.join("db.json").exists());

    let _ = fs::remove_dir_all(home);
}
