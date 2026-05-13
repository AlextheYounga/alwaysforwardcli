use sqlx::{Connection, Row, SqliteConnection, sqlite::SqliteConnectOptions};
use std::env::{current_dir, temp_dir};
use std::fs;
use std::io::Error as IoError;
use std::path::{Path, PathBuf};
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

fn run(home: &PathBuf, args: &[&str]) -> Result<Output, IoError> {
    Command::new(bin_path()).args(args).env("ALWAYSFORWARD_HOME", home).output()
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

fn goals_count(home: &Path) -> i64 {
    if let Some((runtime, mut connection)) = open_connection(home) {
        let count_result =
            runtime.block_on(sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM goals").fetch_one(&mut connection));
        assert!(count_result.is_ok());
        return count_result.unwrap_or_default();
    }
    0
}

fn goal_title_by_id(home: &Path, goal_id: &str) -> Option<String> {
    if let Some((runtime, mut connection)) = open_connection(home) {
        let row_result = runtime
            .block_on(sqlx::query("SELECT title FROM goals WHERE id=?1").bind(goal_id).fetch_optional(&mut connection));
        assert!(row_result.is_ok());
        if let Ok(Some(row)) = row_result {
            return Some(row.get::<String, _>(0));
        }
    }
    None
}

fn insert_goal(home: &Path, goal_id: &str, title: &str) {
    if let Some((runtime, mut connection)) = open_connection(home) {
        let insert_result = runtime.block_on(
            sqlx::query(
                "INSERT INTO goals (id,title,description,success_criteria,due_date,completed_date,target_value,target_units,status,priority,notes,created_at,updated_at)
                 VALUES (?1,?2,'','done','2030-01-01',NULL,NULL,NULL,'ACTIVE','MEDIUM','','2030-01-01T00:00:00Z','2030-01-01T00:00:00Z')",
            )
            .bind(goal_id)
            .bind(title)
            .execute(&mut connection),
        );
        assert!(insert_result.is_ok());
    } else {
        panic!("failed to open sqlite connection");
    }
}

fn write_snapshot(home: &Path, goal_row: serde_json::Value) {
    let snapshot = serde_json::json!({
        "goals": [goal_row],
        "milestones": [],
        "actions": [],
        "burns": [],
        "ideas": [],
        "settings": [],
        "memories": [],
        "memory_tags": []
    });
    let write_result = fs::write(home.join("db.json"), serde_json::to_vec_pretty(&snapshot).unwrap_or_default());
    assert!(write_result.is_ok());
}

fn valid_goal(id: &str, title: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "title": title,
        "description": "",
        "success_criteria": "done",
        "due_date": "2030-01-01",
        "completed_date": serde_json::Value::Null,
        "target_value": serde_json::Value::Null,
        "target_units": serde_json::Value::Null,
        "status": "ACTIVE",
        "priority": "MEDIUM",
        "notes": "",
        "created_at": "2030-01-01T00:00:00Z",
        "updated_at": "2030-01-01T00:00:00Z"
    })
}

#[test]
fn import_upsert_reads_snapshot_and_writes_rows() {
    let home = new_home("import-upsert");
    let init_result = run(&home, &["init"]);
    assert!(init_result.is_ok());

    write_snapshot(&home, valid_goal("goal-1", "from import"));
    let output_result = run(&home, &["import", "--from", "db.json"]);
    assert!(output_result.is_ok());
    if let Ok(output) = output_result {
        assert!(output.status.success());
    }

    assert_eq!(goals_count(&home), 1);
    assert_eq!(goal_title_by_id(&home, "goal-1"), Some("from import".to_string()));
    let _ = fs::remove_dir_all(home);
}

#[test]
fn import_dry_run_validates_but_does_not_write() {
    let home = new_home("import-dry-run");
    let init_result = run(&home, &["init"]);
    assert!(init_result.is_ok());

    write_snapshot(&home, valid_goal("goal-2", "dry run"));
    let output_result = run(&home, &["import", "--from", "db.json", "--dry-run"]);
    assert!(output_result.is_ok());
    if let Ok(output) = output_result {
        assert!(output.status.success());
    }

    assert_eq!(goals_count(&home), 0);
    let _ = fs::remove_dir_all(home);
}

#[test]
fn import_strict_rejects_unknown_fields() {
    let home = new_home("import-strict");
    let init_result = run(&home, &["init"]);
    assert!(init_result.is_ok());

    let mut goal = valid_goal("goal-3", "strict");
    if let Some(object) = goal.as_object_mut() {
        object.insert("unknown_field".to_string(), serde_json::json!("x"));
    }
    write_snapshot(&home, goal);

    let output_result = run(&home, &["import", "--from", "db.json", "--strict"]);
    assert!(output_result.is_ok());
    if let Ok(output) = output_result {
        assert!(!output.status.success());
    }
    let _ = fs::remove_dir_all(home);
}

#[test]
fn import_replace_replaces_existing_rows() {
    let home = new_home("import-replace");
    let init_result = run(&home, &["init"]);
    assert!(init_result.is_ok());

    insert_goal(&home, "seed-goal", "seed");

    write_snapshot(&home, valid_goal("goal-4", "replace title"));
    let output_result = run(&home, &["import", "--from", "db.json", "--replace"]);
    assert!(output_result.is_ok());
    if let Ok(output) = output_result {
        assert!(output.status.success());
    }

    assert_eq!(goals_count(&home), 1);
    assert_eq!(goal_title_by_id(&home, "goal-4"), Some("replace title".to_string()));
    let _ = fs::remove_dir_all(home);
}
