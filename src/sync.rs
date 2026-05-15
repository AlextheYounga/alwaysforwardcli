use crate::config::AppPaths;
use crate::db::open_connection;
use crate::error::AppError;
use serde::{Deserialize, Serialize};
use sqlx::{
    Column, Connection, Row, Sqlite, SqliteConnection, query::Query, sqlite::SqliteArguments, sqlite::SqliteRow,
};
use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

#[derive(Debug, Serialize, Deserialize)]
struct Export {
    goals: Vec<serde_json::Value>,
    milestones: Vec<serde_json::Value>,
    actions: Vec<serde_json::Value>,
    burns: Vec<serde_json::Value>,
    ideas: Vec<serde_json::Value>,
    timeblocks: Vec<serde_json::Value>,
    settings: Vec<serde_json::Value>,
    memories: Vec<serde_json::Value>,
    memory_tags: Vec<serde_json::Value>,
}

pub enum ImportMode {
    Upsert,
    Replace,
}

pub struct ImportOptions {
    pub from: String,
    pub dry_run: bool,
    pub strict: bool,
    pub mode: ImportMode,
    pub backup_db: bool,
}

pub struct TableImportReport {
    pub table: String,
    pub inserted: usize,
    pub updated: usize,
    pub skipped: usize,
    pub errors: usize,
}

pub struct ImportReport {
    pub tables: Vec<TableImportReport>,
}

struct ColumnInfo {
    name: String,
    not_null: bool,
    has_default: bool,
}

struct DryRunOptions<'a> {
    strict: bool,
    mode: &'a ImportMode,
}

const TABLES: [&str; 9] =
    ["goals", "milestones", "actions", "burns", "ideas", "timeblocks", "settings", "memories", "memory_tags"];

pub async fn run_sync_push(paths: &AppPaths) -> Result<(), AppError> {
    let mut connection = open_connection(paths).await?;
    write_snapshot_json(&mut connection, paths).await?;

    run_git(&paths.root, ["add", "db.json"])?;

    let status = Command::new("git").arg("-C").arg(&paths.root).arg("status").arg("--porcelain").output()?;
    if !status.stdout.is_empty() {
        run_git(&paths.root, ["commit", "-m", "chore: sync snapshot"])?;
    }

    if has_tracking_branch(&paths.root)? {
        run_git(&paths.root, ["push"])?;
    }

    Ok(())
}

pub async fn run_sync_pull(paths: &AppPaths) -> Result<(), AppError> {
    let pull_output = run_git_output(&paths.root, ["pull", "--rebase"])?;
    if !pull_output.status.success() {
        let stderr = String::from_utf8_lossy(&pull_output.stderr);
        let stdout = String::from_utf8_lossy(&pull_output.stdout);
        let git_message = format!("{stderr}\n{stdout}");

        if is_merge_conflict_error(&git_message) {
            if paths.json_path.exists() {
                let conflict_path = paths.root.join(format!("db.json.conflict-{}", ulid::Ulid::new()));
                fs::copy(&paths.json_path, conflict_path)?;
            }
            return Ok(());
        }

        let trimmed = git_message.trim();
        let detail = if trimmed.is_empty() { "unknown git error" } else { trimmed };
        return Err(AppError::InvalidInput(format!("git pull --rebase failed: {detail}")));
    }

    if !paths.json_path.exists() {
        return Err(AppError::InvalidInput("db.json not found after pull".to_string()));
    }

    let mut connection = open_connection(paths).await?;
    import_snapshot_from_json_path(&mut connection, &paths.json_path).await?;
    write_snapshot_json(&mut connection, paths).await?;
    Ok(())
}

async fn write_snapshot_json(connection: &mut SqliteConnection, paths: &AppPaths) -> Result<(), AppError> {
    let export = export_db(connection).await?;
    let temp_path = paths.root.join("db.json.tmp");
    fs::write(&temp_path, serde_json::to_vec_pretty(&export)?)?;
    fs::rename(temp_path, &paths.json_path)?;
    Ok(())
}

fn has_tracking_branch(root: &Path) -> Result<bool, AppError> {
    let output = run_git_output(root, ["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"])?;
    Ok(output.status.success())
}

pub async fn run_import(
    connection: &mut SqliteConnection,
    paths: &AppPaths,
    options: ImportOptions,
) -> Result<ImportReport, AppError> {
    let from_path = if Path::new(&options.from).is_absolute() {
        Path::new(&options.from).to_path_buf()
    } else {
        paths.root.join(&options.from)
    };
    let bytes = fs::read(from_path)?;
    let snapshot: Export = serde_json::from_slice(&bytes)?;

    let mut report = ImportReport { tables: Vec::new() };
    let dry_run_options = DryRunOptions { strict: options.strict, mode: &options.mode };
    for table in TABLES {
        report.tables.push(dry_run_table(connection, table, rows_for_table(&snapshot, table), &dry_run_options).await?);
    }

    if options.dry_run {
        return Ok(report);
    }

    if options.backup_db && paths.db_path.exists() {
        let backup_path = paths.root.join(format!("alwaysforward.db.backup-{}", ulid::Ulid::new()));
        fs::copy(&paths.db_path, backup_path)?;
    }

    let mut tx = connection.begin().await?;
    for table in TABLES {
        if matches!(options.mode, ImportMode::Replace) {
            let delete_sql = format!("DELETE FROM {table}");
            sqlx::query(&delete_sql).execute(&mut *tx).await?;
        }
        upsert_table(&mut tx, table, rows_for_table(&snapshot, table)).await?;
    }
    tx.commit().await?;

    Ok(report)
}

fn rows_for_table<'a>(snapshot: &'a Export, table: &str) -> &'a [serde_json::Value] {
    match table {
        "goals" => &snapshot.goals,
        "milestones" => &snapshot.milestones,
        "actions" => &snapshot.actions,
        "burns" => &snapshot.burns,
        "ideas" => &snapshot.ideas,
        "timeblocks" => &snapshot.timeblocks,
        "settings" => &snapshot.settings,
        "memories" => &snapshot.memories,
        "memory_tags" => &snapshot.memory_tags,
        _ => &[],
    }
}

async fn dry_run_table(
    connection: &mut SqliteConnection,
    table: &str,
    rows: &[serde_json::Value],
    options: &DryRunOptions<'_>,
) -> Result<TableImportReport, AppError> {
    let columns = table_columns(connection, table).await?;
    let known: HashSet<&str> = columns.iter().map(|column| column.name.as_str()).collect();
    let required: HashSet<&str> = columns
        .iter()
        .filter(|column| column.not_null && !column.has_default)
        .map(|column| column.name.as_str())
        .collect();

    let existing = existing_conflict_keys(connection, table).await?;
    let mut inserted = 0;
    let mut updated = 0;
    let mut skipped = 0;
    let mut errors = 0;

    for row in rows {
        let Some(object) = row.as_object() else {
            errors += 1;
            continue;
        };

        if options.strict {
            for field in object.keys() {
                if !known.contains(field.as_str()) {
                    return Err(AppError::InvalidInput(format!("{table}: unknown field {field}")));
                }
            }
            for field in &required {
                if !object.contains_key(*field) {
                    return Err(AppError::InvalidInput(format!("{table}: missing required field {field}")));
                }
            }
        } else {
            skipped += object.keys().filter(|field| !known.contains(field.as_str())).count();
        }

        if matches!(options.mode, ImportMode::Replace) {
            inserted += 1;
            continue;
        }

        if let Some(key) = row_conflict_key(table, object)
            && existing.contains(&key)
        {
            updated += 1;
        } else {
            inserted += 1;
        }
    }

    Ok(TableImportReport { table: table.to_string(), inserted, updated, skipped, errors })
}

async fn table_columns(connection: &mut SqliteConnection, table: &str) -> Result<Vec<ColumnInfo>, AppError> {
    let pragma = format!("PRAGMA table_info({table})");
    let rows = sqlx::query(&pragma).fetch_all(&mut *connection).await?;
    let mut out = Vec::new();
    for row in rows {
        let name: String = row.get("name");
        let not_null: i64 = row.get("notnull");
        let default_value: Option<String> = row.get("dflt_value");
        out.push(ColumnInfo { name, not_null: not_null == 1, has_default: default_value.is_some() });
    }
    Ok(out)
}

async fn existing_conflict_keys(connection: &mut SqliteConnection, table: &str) -> Result<HashSet<String>, AppError> {
    let mut keys = HashSet::new();
    if table == "memory_tags" {
        let rows = sqlx::query("SELECT memory_id, tag FROM memory_tags").fetch_all(&mut *connection).await?;
        for row in rows {
            let memory_id: String = row.get(0);
            let tag: String = row.get(1);
            keys.insert(format!("{memory_id}::{tag}"));
        }
        return Ok(keys);
    }

    let query = format!("SELECT id FROM {table}");
    let rows = sqlx::query(&query).fetch_all(&mut *connection).await?;
    for row in rows {
        let id: String = row.get(0);
        keys.insert(id);
    }
    Ok(keys)
}

fn row_conflict_key(table: &str, object: &serde_json::Map<String, serde_json::Value>) -> Option<String> {
    if table == "memory_tags" {
        let memory_id = object.get("memory_id")?.as_str()?;
        let tag = object.get("tag")?.as_str()?;
        return Some(format!("{memory_id}::{tag}"));
    }
    object.get("id")?.as_str().map(str::to_string)
}

async fn export_db(connection: &mut SqliteConnection) -> Result<Export, AppError> {
    Ok(Export {
        goals: read_table(connection, "goals").await?,
        milestones: read_table(connection, "milestones").await?,
        actions: read_table(connection, "actions").await?,
        burns: read_table(connection, "burns").await?,
        ideas: read_table(connection, "ideas").await?,
        timeblocks: read_table(connection, "timeblocks").await?,
        settings: read_table(connection, "settings").await?,
        memories: read_table(connection, "memories").await?,
        memory_tags: read_table(connection, "memory_tags").await?,
    })
}

async fn import_snapshot_from_json_path(connection: &mut SqliteConnection, path: &Path) -> Result<(), AppError> {
    let bytes = fs::read(path)?;
    let snapshot: Export = serde_json::from_slice(&bytes)?;
    apply_snapshot_to_db(connection, &snapshot).await
}

async fn apply_snapshot_to_db(connection: &mut SqliteConnection, snapshot: &Export) -> Result<(), AppError> {
    let mut tx = connection.begin().await?;

    upsert_table(&mut tx, "goals", &snapshot.goals).await?;
    upsert_table(&mut tx, "milestones", &snapshot.milestones).await?;
    upsert_table(&mut tx, "actions", &snapshot.actions).await?;
    upsert_table(&mut tx, "burns", &snapshot.burns).await?;
    upsert_table(&mut tx, "ideas", &snapshot.ideas).await?;
    upsert_table(&mut tx, "timeblocks", &snapshot.timeblocks).await?;
    upsert_table(&mut tx, "settings", &snapshot.settings).await?;
    upsert_table(&mut tx, "memories", &snapshot.memories).await?;
    upsert_table(&mut tx, "memory_tags", &snapshot.memory_tags).await?;

    tx.commit().await?;
    Ok(())
}

async fn upsert_table(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    table: &str,
    rows: &[serde_json::Value],
) -> Result<(), AppError> {
    for row in rows {
        let Some(object) = row.as_object() else {
            return Err(AppError::InvalidInput(format!("invalid snapshot row for table {table}")));
        };

        let table_columns = table_columns_from_row(tx, table).await?;
        let table_column_set: HashSet<&str> = table_columns.iter().map(String::as_str).collect();
        let columns: Vec<&str> =
            object.keys().map(String::as_str).filter(|column| table_column_set.contains(*column)).collect();
        if columns.is_empty() {
            continue;
        }

        let placeholders = (1..=columns.len()).map(|index| format!("?{index}")).collect::<Vec<_>>().join(",");
        let update_assignments = columns
            .iter()
            .filter(|column| !is_conflict_column(table, column))
            .map(|column| format!("{column}=excluded.{column}"))
            .collect::<Vec<_>>()
            .join(",");

        let conflict_target = conflict_target_for_table(table);
        let query_sql = if update_assignments.is_empty() {
            format!(
                "INSERT INTO {table} ({}) VALUES ({placeholders}) ON CONFLICT({conflict_target}) DO NOTHING",
                columns.join(",")
            )
        } else {
            format!(
                "INSERT INTO {table} ({}) VALUES ({placeholders}) ON CONFLICT({conflict_target}) DO UPDATE SET {update_assignments}",
                columns.join(",")
            )
        };

        let mut query = sqlx::query(&query_sql);
        for column in &columns {
            let value = object
                .get(*column)
                .ok_or_else(|| AppError::InvalidInput(format!("missing column {column} value for table {table}")))?;
            query = bind_json_value(query, value);
        }

        query.execute(&mut **tx).await?;
    }

    Ok(())
}

async fn table_columns_from_row(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    table: &str,
) -> Result<Vec<String>, AppError> {
    let pragma = format!("PRAGMA table_info({table})");
    let rows = sqlx::query(&pragma).fetch_all(&mut **tx).await?;
    let mut columns = Vec::new();
    for row in rows {
        let name: String = row.get("name");
        columns.push(name);
    }
    Ok(columns)
}

fn conflict_target_for_table(table: &str) -> &'static str {
    match table {
        "memory_tags" => "memory_id,tag",
        _ => "id",
    }
}

fn is_conflict_column(table: &str, column: &&str) -> bool {
    if table == "memory_tags" { *column == "memory_id" || *column == "tag" } else { *column == "id" }
}

fn bind_json_value<'q>(
    query: Query<'q, Sqlite, SqliteArguments<'q>>,
    value: &serde_json::Value,
) -> Query<'q, Sqlite, SqliteArguments<'q>> {
    match value {
        serde_json::Value::Null => query.bind(Option::<String>::None),
        serde_json::Value::String(text) => query.bind(text.clone()),
        serde_json::Value::Number(number) => {
            if let Some(integer) = number.as_i64() {
                query.bind(integer)
            } else if let Some(float) = number.as_f64() {
                query.bind(float)
            } else {
                query.bind(number.to_string())
            }
        }
        serde_json::Value::Bool(flag) => query.bind(i64::from(*flag)),
        serde_json::Value::Array(_) | serde_json::Value::Object(_) => query.bind(value.to_string()),
    }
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
    use super::{Export, apply_snapshot_to_db, is_merge_conflict_error};
    use crate::schema::ensure_schema;
    use sqlx::Connection;

    fn snapshot_with_goal(goal_title: &str) -> Export {
        Export {
            goals: vec![serde_json::json!({
                "id": "goal-1",
                "title": goal_title,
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
            })],
            milestones: vec![],
            actions: vec![],
            burns: vec![],
            ideas: vec![],
            settings: vec![],
            memories: vec![],
            memory_tags: vec![],
        }
    }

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

    #[tokio::test]
    async fn snapshot_import_upserts_without_deleting_existing_rows() {
        let connect_result = sqlx::SqliteConnection::connect("sqlite::memory:").await;
        assert!(connect_result.is_ok());
        let mut connection = connect_result.unwrap_or_else(|_| unreachable!());

        let schema_result = ensure_schema(&mut connection).await;
        assert!(schema_result.is_ok());

        let first_snapshot = snapshot_with_goal("first title");
        let first_import_result = apply_snapshot_to_db(&mut connection, &first_snapshot).await;
        assert!(first_import_result.is_ok());

        let third_snapshot = snapshot_with_goal("updated title");
        let third_import_result = apply_snapshot_to_db(&mut connection, &third_snapshot).await;
        assert!(third_import_result.is_ok());

        let second_snapshot = Export { goals: vec![], ..snapshot_with_goal("unused") };
        let second_import_result = apply_snapshot_to_db(&mut connection, &second_snapshot).await;
        assert!(second_import_result.is_ok());

        let count_result = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM goals").fetch_one(&mut connection).await;
        assert!(count_result.is_ok());
        if let Ok(count) = count_result {
            assert_eq!(count, 1);
        }

        let title_result = sqlx::query_scalar::<_, String>("SELECT title FROM goals WHERE id='goal-1'")
            .fetch_one(&mut connection)
            .await;
        assert!(title_result.is_ok());
        if let Ok(title) = title_result {
            assert_eq!(title, "updated title");
        }
    }
}
