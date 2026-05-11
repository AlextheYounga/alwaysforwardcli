use sqlx::{Connection, Row, SqliteConnection, sqlite::SqliteConnectOptions};
use std::env::{current_dir, temp_dir};
use std::fs;
use std::io::Error as IoError;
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

fn first_goal_id(home: &Path) -> Option<String> {
    if let Some((runtime, mut connection)) = open_connection(home) {
        let id_result = runtime.block_on(sqlx::query("SELECT id FROM goals LIMIT 1").fetch_one(&mut connection));
        assert!(id_result.is_ok());
        if let Ok(row) = id_result {
            return Some(row.get::<String, _>(0));
        }
    }
    None
}

fn goal_description_notes(home: &Path, id: &str) -> Option<(String, String)> {
    if let Some((runtime, mut connection)) = open_connection(home) {
        let result = runtime.block_on(
            sqlx::query("SELECT description, notes FROM goals WHERE id=?1").bind(id).fetch_one(&mut connection),
        );
        assert!(result.is_ok());
        if let Ok(row) = result {
            return Some((row.get::<String, _>(0), row.get::<String, _>(1)));
        }
    }
    None
}

#[test]
fn goals_update_changes_description_and_notes() {
    let home = new_home("update-goal");
    let create_output = run(&home, &["goals", "add", "--title", "goal", "--success-criteria", "done"]);
    assert!(create_output.is_ok());

    let id_result = first_goal_id(&home);
    assert!(id_result.is_some());
    let id_value = id_result.unwrap_or_default();

    let update_output = run(&home, &["goals", "update", "--id", &id_value, "--description", "desc", "--notes", "note"]);
    assert!(update_output.is_ok());
    if let Ok(output) = update_output {
        assert!(output.status.success());
    }

    let row_result = goal_description_notes(&home, &id_value);
    assert!(row_result.is_some());
    if let Some((description, notes)) = row_result {
        assert_eq!(description, "desc");
        assert_eq!(notes, "note");
    }

    let _ = fs::remove_dir_all(home);
}
