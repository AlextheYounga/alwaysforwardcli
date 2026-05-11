use crate::config::AppPaths;
use crate::error::AppError;
use rusqlite::Connection;
use rusqlite::types::Value as SqliteValue;
use serde::Serialize;
use std::env::current_exe;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Serialize)]
struct Export {
    goals: Vec<serde_json::Value>,
    milestones: Vec<serde_json::Value>,
    actions: Vec<serde_json::Value>,
    burns: Vec<serde_json::Value>,
    ideas: Vec<serde_json::Value>,
    settings: Vec<serde_json::Value>,
}

pub fn spawn_sync_worker() -> Result<(), AppError> {
    let exe = current_exe()?;
    Command::new(exe).arg("sync-worker").stdout(Stdio::null()).stderr(Stdio::null()).stdin(Stdio::null()).spawn()?;
    Ok(())
}

pub fn run_sync_worker(paths: &AppPaths) -> Result<(), AppError> {
    let connection = Connection::open(&paths.db_path)?;
    let export = Export {
        goals: read_table(&connection, "goals")?,
        milestones: read_table(&connection, "milestones")?,
        actions: read_table(&connection, "actions")?,
        burns: read_table(&connection, "burns")?,
        ideas: read_table(&connection, "ideas")?,
        settings: read_table(&connection, "settings")?,
    };

    let temp_path = paths.root.join("db.json.tmp");
    fs::write(&temp_path, serde_json::to_vec_pretty(&export)?)?;
    fs::rename(temp_path, &paths.json_path)?;

    let status = Command::new("git").arg("-C").arg(&paths.root).arg("status").arg("--porcelain").output()?;

    if !status.stdout.is_empty() {
        run_git(&paths.root, ["add", "db.json"])?;
        run_git(&paths.root, ["commit", "--no-verify", "-m", "sync"])?;
        if run_git(&paths.root, ["pull", "--rebase"]).is_err() {
            let conflict_path = paths.root.join(format!("db.json.conflict-{}", ulid::Ulid::new()));
            fs::copy(&paths.json_path, conflict_path)?;
            return Ok(());
        }
        run_git(&paths.root, ["push"])?;
    }

    Ok(())
}

pub fn has_conflict(paths: &AppPaths) -> Result<bool, AppError> {
    for entry_result in fs::read_dir(&paths.root)? {
        let entry = entry_result?;
        if let Some(name) = entry.file_name().to_str()
            && name.starts_with("db.json.conflict-")
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn read_table(connection: &Connection, table: &str) -> Result<Vec<serde_json::Value>, AppError> {
    let query = format!("SELECT * FROM {table}");
    let mut statement = connection.prepare(query.as_str())?;
    let column_names: Vec<String> = statement.column_names().into_iter().map(str::to_string).collect();

    let mut rows = statement.query([])?;
    let mut out = Vec::new();

    while let Some(row) = rows.next()? {
        let mut object = serde_json::Map::new();
        for (index, name) in column_names.iter().enumerate() {
            let value: SqliteValue = row.get(index)?;
            object.insert(name.clone(), sqlite_value_to_json(value));
        }
        out.push(serde_json::Value::Object(object));
    }

    Ok(out)
}

fn sqlite_value_to_json(value: SqliteValue) -> serde_json::Value {
    match value {
        SqliteValue::Integer(number) => serde_json::Value::from(number),
        SqliteValue::Real(number) => serde_json::Value::from(number),
        SqliteValue::Text(text) => serde_json::Value::from(text),
        SqliteValue::Null | SqliteValue::Blob(_) => serde_json::Value::Null,
    }
}

fn run_git<const N: usize>(root: &Path, args: [&str; N]) -> Result<(), AppError> {
    let status = Command::new("git").arg("-C").arg(root).args(args).status()?;
    if status.success() {
        return Ok(());
    }
    Err(AppError::InvalidInput("git command failed"))
}
