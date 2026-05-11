use sqlx::{Connection, SqliteConnection, sqlite::SqliteConnectOptions};
use std::env::{current_dir, temp_dir};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, id};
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

#[test]
fn goal_status_enum_rejects_invalid_value() {
    let home = temp_dir().join(format!("alwaysforward-enum-{}", id()));
    let _ = fs::remove_dir_all(&home);
    let _ = fs::create_dir_all(&home);

    let output_result = Command::new(bin_path()).arg("init").env("ALWAYSFORWARD_HOME", &home).output();
    assert!(output_result.is_ok());

    let runtime = Runtime::new();
    assert!(runtime.is_ok());
    if let Ok(runtime) = runtime {
        let db_url = format!("sqlite:{}", home.join("alwaysforward.db").display());
        let options = SqliteConnectOptions::from_str(&db_url);
        assert!(options.is_ok());
        if let Ok(options) = options {
            let connection_result = runtime.block_on(SqliteConnection::connect_with(&options));
            assert!(connection_result.is_ok());
            if let Ok(mut connection) = connection_result {
                let insert_result = runtime.block_on(
                    sqlx::query(
                        "INSERT INTO goals (id,title,description,success_criteria,due_date,completed_date,target_value,target_units,status,notes,created_at,updated_at)
                         VALUES (?1,?2,'',?3,?4,NULL,NULL,NULL,?5,'',?6,?6)",
                    )
                    .bind("01JTESTSTATUSINVALID000000000")
                    .bind("g")
                    .bind("c")
                    .bind("2099-01-01")
                    .bind("NOPE")
                    .bind("2026-01-01T00:00:00Z")
                    .execute(&mut connection),
                );
                assert!(insert_result.is_err());
            }
        }
    }

    let _ = fs::remove_dir_all(home);
}
