use sqlx::{Connection, Row, SqliteConnection, sqlite::SqliteConnectOptions};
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

fn first_id(home: &Path, table: &str) -> Option<String> {
    if let Some((runtime, mut connection)) = open_connection(home) {
        let query = format!("SELECT id FROM {table} LIMIT 1");
        let row_result = runtime.block_on(sqlx::query(&query).fetch_one(&mut connection));
        assert!(row_result.is_ok());
        if let Ok(row) = row_result {
            return Some(row.get::<String, _>(0));
        }
    }
    None
}

fn read_priority(home: &Path, table: &str, id: &str) -> Option<String> {
    if let Some((runtime, mut connection)) = open_connection(home) {
        let query = format!("SELECT priority FROM {table} WHERE id=?1");
        let row_result = runtime.block_on(sqlx::query(&query).bind(id).fetch_one(&mut connection));
        assert!(row_result.is_ok());
        if let Ok(row) = row_result {
            return Some(row.get::<String, _>(0));
        }
    }
    None
}

#[test]
fn priorities_default_and_can_be_updated_across_core_items() {
    let home = new_home("priority-flow");

    let goal_output =
        run(&home, &["goals", "add", "--title", "goal", "--success-criteria", "done", "--priority", "HIGH"]);
    assert!(goal_output.status.success());

    let goal_id = first_id(&home, "goals").unwrap_or_default();
    assert!(!goal_id.is_empty());
    let goal_priority = read_priority(&home, "goals", &goal_id).unwrap_or_default();
    assert_eq!(goal_priority, "HIGH");

    let milestone_output =
        run(&home, &["milestones", "add", "--goal-id", &goal_id, "--title", "ms", "--success-criteria", "done"]);
    assert!(milestone_output.status.success());
    let milestone_id = first_id(&home, "milestones").unwrap_or_default();
    assert!(!milestone_id.is_empty());
    let milestone_priority = read_priority(&home, "milestones", &milestone_id).unwrap_or_default();
    assert_eq!(milestone_priority, "MEDIUM");

    let action_output = run(
        &home,
        &[
            "actions",
            "add",
            "--goal-id",
            &goal_id,
            "--milestone-id",
            &milestone_id,
            "--title",
            "action",
            "--success-criteria",
            "done",
            "--priority",
            "LOW",
        ],
    );
    assert!(action_output.status.success());
    let action_id = first_id(&home, "actions").unwrap_or_default();
    assert!(!action_id.is_empty());
    let action_priority = read_priority(&home, "actions", &action_id).unwrap_or_default();
    assert_eq!(action_priority, "LOW");

    let burn_output = run(&home, &["burns", "add", "--title", "burn", "--success-criteria", "done"]);
    assert!(burn_output.status.success());
    let burn_id = first_id(&home, "burns").unwrap_or_default();
    assert!(!burn_id.is_empty());
    let burn_priority = read_priority(&home, "burns", &burn_id).unwrap_or_default();
    assert_eq!(burn_priority, "MEDIUM");

    let update_output = run(&home, &["milestones", "update", "--id", &milestone_id, "--priority", "HIGH"]);
    assert!(update_output.status.success());
    let updated_milestone_priority = read_priority(&home, "milestones", &milestone_id).unwrap_or_default();
    assert_eq!(updated_milestone_priority, "HIGH");

    let _ = fs::remove_dir_all(home);
}
