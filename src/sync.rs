use crate::config::AppPaths;
use crate::db::open_connection;
use crate::error::AppError;
use serde::Serialize;
use sqlx::{Column, Row, SqliteConnection, sqlite::SqliteRow};
use std::env::current_exe;
use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

#[derive(Serialize)]
struct Export {
    goals: Vec<serde_json::Value>,
    milestones: Vec<serde_json::Value>,
    actions: Vec<serde_json::Value>,
    burns: Vec<serde_json::Value>,
    ideas: Vec<serde_json::Value>,
    settings: Vec<serde_json::Value>,
    memories: Vec<serde_json::Value>,
    memory_tags: Vec<serde_json::Value>,
}

pub fn spawn_sync_worker() -> Result<(), AppError> {
    let exe = current_exe()?;
    Command::new(exe).arg("sync-worker").stdout(Stdio::null()).stderr(Stdio::null()).stdin(Stdio::null()).spawn()?;
    Ok(())
}

pub async fn run_sync_worker(paths: &AppPaths) -> Result<(), AppError> {
    let mut connection = open_connection(paths).await?;
    let export = Export {
        goals: read_table(&mut connection, "goals").await?,
        milestones: read_table(&mut connection, "milestones").await?,
        actions: read_table(&mut connection, "actions").await?,
        burns: read_table(&mut connection, "burns").await?,
        ideas: read_table(&mut connection, "ideas").await?,
        settings: read_table(&mut connection, "settings").await?,
        memories: read_table(&mut connection, "memories").await?,
        memory_tags: read_table(&mut connection, "memory_tags").await?,
    };

    let temp_path = paths.root.join("db.json.tmp");
    fs::write(&temp_path, serde_json::to_vec_pretty(&export)?)?;
    fs::rename(temp_path, &paths.json_path)?;

    let status = Command::new("git").arg("-C").arg(&paths.root).arg("status").arg("--porcelain").output()?;

    if !status.stdout.is_empty() {
        run_git(&paths.root, ["add", "db.json"])?;
        run_git(&paths.root, ["commit", "--no-verify", "-m", "sync"])?;
        let pull_output = run_git_output(&paths.root, ["pull", "--rebase"])?;
        if !pull_output.status.success() {
            let stderr = String::from_utf8_lossy(&pull_output.stderr);
            let stdout = String::from_utf8_lossy(&pull_output.stdout);
            let git_message = format!("{stderr}\n{stdout}");

            if is_merge_conflict_error(&git_message) {
                let conflict_path = paths.root.join(format!("db.json.conflict-{}", ulid::Ulid::new()));
                fs::copy(&paths.json_path, conflict_path)?;
                return Ok(());
            }

            let trimmed = git_message.trim();
            let detail = if trimmed.is_empty() { "unknown git error" } else { trimmed };
            return Err(AppError::InvalidInput(format!("git pull --rebase failed: {detail}")));
        }
        run_git(&paths.root, ["push"])?;
    }

    Ok(())
}

pub fn has_conflict(paths: &AppPaths) -> Result<bool, AppError> {
    if !paths.root.exists() {
        return Ok(false);
    }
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
    let output = run_git_output(root, args)?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let message = format!("{}\n{}", stderr.trim(), stdout.trim());
    let detail = message.trim();
    if detail.is_empty() {
        return Err(AppError::InvalidInput("git command failed".to_string()));
    }
    Err(AppError::InvalidInput(format!("git command failed: {detail}")))
}

fn run_git_output<const N: usize>(root: &Path, args: [&str; N]) -> Result<Output, AppError> {
    Command::new("git").arg("-C").arg(root).args(args).output().map_err(AppError::from)
}

fn is_merge_conflict_error(message: &str) -> bool {
    let normalized = message.to_ascii_lowercase();
    normalized.contains("conflict (")
        || normalized.contains("merge conflict")
        || normalized.contains("resolve all conflicts manually")
}

#[cfg(test)]
mod tests {
    use super::is_merge_conflict_error;

    #[test]
    fn detects_pull_rebase_conflict_message() {
        let stderr = "CONFLICT (content): Merge conflict in db.json\n";
        assert!(is_merge_conflict_error(stderr));
    }

    #[test]
    fn does_not_treat_missing_tracking_as_merge_conflict() {
        let stderr = "There is no tracking information for the current branch.\n";
        assert!(!is_merge_conflict_error(stderr));
    }
}
