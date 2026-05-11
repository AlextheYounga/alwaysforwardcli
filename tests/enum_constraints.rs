use rusqlite::{Connection, params};
use std::env::{current_dir, temp_dir};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, id};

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

#[test]
fn goal_status_enum_rejects_invalid_value() {
    let home = temp_dir().join(format!("alwaysforward-enum-{}", id()));
    let _ = fs::remove_dir_all(&home);
    let _ = fs::create_dir_all(&home);

    let output_result = Command::new(bin_path()).arg("init").env("ALWAYSFORWARD_HOME", &home).output();
    assert!(output_result.is_ok());

    let db_path = home.join("alwaysforward.db");
    let connection_result = Connection::open(&db_path);
    assert!(connection_result.is_ok());

    if let Ok(connection) = connection_result {
        let insert_result = connection.execute(
            "INSERT INTO goals (id,title,description,success_criteria,due_date,completed_date,target_value,target_units,status,notes,created_at,updated_at)
             VALUES (?1,?2,'',?3,?4,NULL,NULL,NULL,?5,'',?6,?6)",
            params![
                "01JTESTSTATUSINVALID000000000",
                "g",
                "c",
                "2099-01-01",
                "NOPE",
                "2026-01-01T00:00:00Z"
            ],
        );
        assert!(insert_result.is_err());
    }

    let _ = fs::remove_dir_all(home);
}
