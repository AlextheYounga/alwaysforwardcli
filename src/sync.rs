use crate::config::AppPaths;
use crate::error::AppError;
use serde::Serialize;
use sqlx::{Column, Connection, Row, SqliteConnection, sqlite::SqliteConnectOptions, sqlite::SqliteRow};
use std::env::current_exe;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::str::FromStr;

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

pub async fn run_sync_worker(paths: &AppPaths) -> Result<(), AppError> {
    let db_url = format!("sqlite:{}", paths.db_path.display());
    let options = SqliteConnectOptions::from_str(&db_url)?.create_if_missing(true);
    let mut connection = SqliteConnection::connect_with(&options).await?;
    let export = Export {
        goals: read_table(&mut connection, "goals").await?,
        milestones: read_table(&mut connection, "milestones").await?,
        actions: read_table(&mut connection, "actions").await?,
        burns: read_table(&mut connection, "burns").await?,
        ideas: read_table(&mut connection, "ideas").await?,
        settings: read_table(&mut connection, "settings").await?,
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

async fn read_table(connection: &mut SqliteConnection, table: &str) -> Result<Vec<serde_json::Value>, AppError> {
    let query = format!("SELECT * FROM {table}");
    let rows = sqlx::query(&query).fetch_all(&mut *connection).await?;
    let mut out = Vec::new();

    for row in rows {
        let mut object = serde_json::Map::new();
        let columns = row.columns();
        for (index, column) in columns.iter().enumerate() {
            object.insert(column.name().to_string(), sqlite_value_to_json(&row, index));
        }
        out.push(serde_json::Value::Object(object));
    }

    Ok(out)
}

fn sqlite_value_to_json(row: &SqliteRow, index: usize) -> serde_json::Value {
    if let Ok(value) = row.try_get::<Option<i64>, _>(index) {
        return value.map_or(serde_json::Value::Null, serde_json::Value::from);
    }
    if let Ok(value) = row.try_get::<Option<f64>, _>(index) {
        return value.map_or(serde_json::Value::Null, serde_json::Value::from);
    }
    if let Ok(value) = row.try_get::<Option<String>, _>(index) {
        return value.map_or(serde_json::Value::Null, serde_json::Value::from);
    }
    serde_json::Value::Null
}

fn run_git<const N: usize>(root: &Path, args: [&str; N]) -> Result<(), AppError> {
    let status = Command::new("git").arg("-C").arg(root).args(args).status()?;
    if status.success() {
        return Ok(());
    }
    Err(AppError::InvalidInput("git command failed"))
}
