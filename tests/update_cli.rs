use rusqlite::{Connection, params};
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
    Command::new(bin_path())
        .args(args)
        .env("ALWAYSFORWARD_HOME", home)
        .output()
}

#[test]
fn goals_update_changes_description_and_notes() {
    let home = new_home("update-goal");
    let create_output = run(
        &home,
        &[
            "goals",
            "add",
            "--title",
            "goal",
            "--success-criteria",
            "done",
        ],
    );
    assert!(create_output.is_ok());

    let db = home.join("alwaysforward.db");
    let connection_result = Connection::open(db);
    assert!(connection_result.is_ok());

    let mut id_value = String::new();
    if let Ok(connection) = connection_result {
        let id_result: Result<String, rusqlite::Error> = connection.query_row(
            "SELECT id FROM goals LIMIT 1",
            [],
            |row| row.get(0),
        );
        assert!(id_result.is_ok());
        if let Ok(id) = id_result {
            id_value = id;
        }
    }
    assert!(!id_value.is_empty());

    let update_output = run(
        &home,
        &[
            "goals",
            "update",
            "--id",
            &id_value,
            "--description",
            "desc",
            "--notes",
            "note",
        ],
    );
    assert!(update_output.is_ok());
    if let Ok(output) = update_output {
        assert!(output.status.success());
    }

    let verify_connection = Connection::open(home.join("alwaysforward.db"));
    assert!(verify_connection.is_ok());
    if let Ok(connection) = verify_connection {
        let result = connection.query_row(
            "SELECT description, notes FROM goals WHERE id=?1",
            params![id_value],
            |row| {
                let description: String = row.get(0)?;
                let notes: String = row.get(1)?;
                Ok((description, notes))
            },
        );
        assert!(result.is_ok());
        if let Ok((description, notes)) = result {
            assert_eq!(description, "desc");
            assert_eq!(notes, "note");
        }
    }

    let _ = fs::remove_dir_all(home);
}
