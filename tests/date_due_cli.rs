use chrono::{Duration, NaiveDate, Utc};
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

fn due_date_for_id(home: &Path, table: &str, row_id: &str) -> Option<NaiveDate> {
    if let Some((runtime, mut connection)) = open_connection(home) {
        let query = format!("SELECT due_date FROM {table} WHERE id=?1");
        let row_result = runtime.block_on(sqlx::query(&query).bind(row_id).fetch_one(&mut connection));
        assert!(row_result.is_ok());
        if let Ok(row) = row_result {
            let due = row.get::<String, _>(0);
            let parsed = NaiveDate::parse_from_str(&due, "%Y-%m-%d");
            assert!(parsed.is_ok());
            if let Ok(date) = parsed {
                return Some(date);
            }
        }
    }
    None
}

#[test]
fn default_due_dates_are_applied_per_model() {
    let home = new_home("default-dates");

    let goal_output = run(&home, &["goals", "add", "--title", "goal", "--success-criteria", "done"]);
    assert!(goal_output.status.success());

    let goal_id = first_id(&home, "goals").unwrap_or_default();
    assert!(!goal_id.is_empty());

    let milestone_output =
        run(&home, &["milestones", "add", "--goal-id", &goal_id, "--title", "ms", "--success-criteria", "done"]);
    assert!(milestone_output.status.success());

    let action_output =
        run(&home, &["actions", "add", "--goal-id", &goal_id, "--title", "act", "--success-criteria", "done"]);
    assert!(action_output.status.success());

    let burn_output = run(&home, &["burns", "add", "--title", "burn", "--success-criteria", "done"]);
    assert!(burn_output.status.success());

    let today = Utc::now().date_naive();
    let goal_due = due_date_for_id(&home, "goals", &goal_id).unwrap_or(today);
    let milestone_id = first_id(&home, "milestones").unwrap_or_default();
    let action_id = first_id(&home, "actions").unwrap_or_default();
    let burn_id = first_id(&home, "burns").unwrap_or_default();
    assert!(!milestone_id.is_empty());
    assert!(!action_id.is_empty());
    assert!(!burn_id.is_empty());
    let milestone_due = due_date_for_id(&home, "milestones", &milestone_id).unwrap_or(today);
    let action_due = due_date_for_id(&home, "actions", &action_id).unwrap_or(today);
    let burn_due = due_date_for_id(&home, "burns", &burn_id).unwrap_or(today);

    assert_eq!(goal_due, today + Duration::days(90));
    assert_eq!(milestone_due, today + Duration::days(14));
    assert_eq!(action_due, today + Duration::days(3));
    assert_eq!(burn_due, today + Duration::days(1));

    let _ = fs::remove_dir_all(home);
}

#[test]
fn goal_due_date_cannot_be_changed_after_creation() {
    let home = new_home("goal-due-immutable");

    let create_output = run(&home, &["goals", "add", "--title", "goal", "--success-criteria", "done"]);
    assert!(create_output.status.success());

    let goal_id = first_id(&home, "goals").unwrap_or_default();
    assert!(!goal_id.is_empty());

    let update_output = run(&home, &["goals", "update", "--id", &goal_id, "--due", "2099-01-01"]);
    assert!(!update_output.status.success());

    let stderr = String::from_utf8_lossy(&update_output.stderr);
    assert!(stderr.contains("goal due date cannot be changed"));

    let _ = fs::remove_dir_all(home);
}
