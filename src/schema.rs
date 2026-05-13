use crate::error::AppError;
use sqlx::{Row, SqliteConnection};

const SCHEMA_SQL: &str = "PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS goals (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT,
    success_criteria TEXT NOT NULL,
    due_date TEXT NOT NULL,
    completed_date TEXT,
    target_value REAL,
    target_units TEXT,
    status TEXT NOT NULL CHECK(status IN ('ACTIVE','ABORTED','FAILED','COMPLETED')),
    priority TEXT NOT NULL DEFAULT 'MEDIUM' CHECK(priority IN ('LOW','MEDIUM','HIGH')),
    notes TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS milestones (
    id TEXT PRIMARY KEY,
    goal_id TEXT NOT NULL,
    title TEXT NOT NULL,
    description TEXT,
    success_criteria TEXT NOT NULL,
    due_date TEXT NOT NULL,
    completed_date TEXT,
    target_value REAL,
    target_units TEXT,
    status TEXT NOT NULL CHECK(status IN ('BACKLOG','IN_PROGRESS','ON_HOLD','BLOCKED','ABORTED','COMPLETED')),
    priority TEXT NOT NULL DEFAULT 'MEDIUM' CHECK(priority IN ('LOW','MEDIUM','HIGH')),
    notes TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY(goal_id) REFERENCES goals(id)
);

CREATE TABLE IF NOT EXISTS actions (
    id TEXT PRIMARY KEY,
    goal_id TEXT NOT NULL,
    milestone_id TEXT,
    title TEXT NOT NULL,
    description TEXT,
    success_criteria TEXT NOT NULL,
    due_date TEXT NOT NULL,
    completed_date TEXT,
    target_value REAL,
    target_units TEXT,
    status TEXT NOT NULL CHECK(status IN ('BACKLOG','IN_PROGRESS','ON_HOLD','BLOCKED','ABORTED','COMPLETED')),
    priority TEXT NOT NULL DEFAULT 'MEDIUM' CHECK(priority IN ('LOW','MEDIUM','HIGH')),
    notes TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY(goal_id) REFERENCES goals(id),
    FOREIGN KEY(milestone_id) REFERENCES milestones(id)
);

CREATE TABLE IF NOT EXISTS burns (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT,
    success_criteria TEXT,
    due_date TEXT NOT NULL,
    completed_date TEXT,
    target_value REAL,
    target_units TEXT,
    status TEXT NOT NULL CHECK(status IN ('BACKLOG','IN_PROGRESS','ON_HOLD','BLOCKED','ABORTED','COMPLETED')),
    priority TEXT NOT NULL DEFAULT 'MEDIUM' CHECK(priority IN ('LOW','MEDIUM','HIGH')),
    notes TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ideas (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT,
    status TEXT NOT NULL CHECK(status IN ('ACTIVE','ARCHIVED')),
    notes TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS settings (
    id TEXT PRIMARY KEY,
    key TEXT NOT NULL UNIQUE,
    value TEXT NOT NULL,
    type TEXT NOT NULL,
    properties TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS memories (
    id TEXT PRIMARY KEY,
    key TEXT NOT NULL UNIQUE,
    content TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_memories_updated_at ON memories(updated_at DESC);

CREATE TABLE IF NOT EXISTS memory_tags (
    memory_id TEXT NOT NULL,
    tag TEXT NOT NULL,
    PRIMARY KEY (memory_id, tag),
    FOREIGN KEY (memory_id) REFERENCES memories(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_memory_tags_tag ON memory_tags(tag);";

pub async fn ensure_schema(connection: &mut SqliteConnection) -> Result<(), AppError> {
    sqlx::raw_sql(SCHEMA_SQL).execute(&mut *connection).await?;
    ensure_priority_column(connection, "goals").await?;
    ensure_priority_column(connection, "milestones").await?;
    ensure_priority_column(connection, "actions").await?;
    ensure_priority_column(connection, "burns").await?;
    ensure_ideas_columns(connection).await?;
    Ok(())
}

async fn ensure_priority_column(connection: &mut SqliteConnection, table: &str) -> Result<(), AppError> {
    let query = format!("PRAGMA table_info({table})");
    let rows = sqlx::query(&query).fetch_all(&mut *connection).await?;
    let has_priority = rows.iter().any(|row| row.try_get::<String, _>(1).is_ok_and(|name| name == "priority"));

    if has_priority {
        return Ok(());
    }

    let alter_sql = format!(
        "ALTER TABLE {table} ADD COLUMN priority TEXT NOT NULL DEFAULT 'MEDIUM' CHECK(priority IN ('LOW','MEDIUM','HIGH'))"
    );
    sqlx::query(&alter_sql).execute(&mut *connection).await?;
    Ok(())
}

async fn ensure_ideas_columns(connection: &mut SqliteConnection) -> Result<(), AppError> {
    let has_success_criteria = table_has_column(connection, "ideas", "success_criteria").await?;
    let has_target_value = table_has_column(connection, "ideas", "target_value").await?;
    let has_target_units = table_has_column(connection, "ideas", "target_units").await?;

    if !has_success_criteria && !has_target_value && !has_target_units {
        return Ok(());
    }

    sqlx::query("ALTER TABLE ideas RENAME TO ideas_old").execute(&mut *connection).await?;
    sqlx::query(
        "CREATE TABLE ideas (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            description TEXT,
            status TEXT NOT NULL CHECK(status IN ('ACTIVE','ARCHIVED')),
            notes TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )",
    )
    .execute(&mut *connection)
    .await?;
    sqlx::query(
        "INSERT INTO ideas (id,title,description,status,notes,created_at,updated_at)
         SELECT id,title,description,status,notes,created_at,updated_at FROM ideas_old",
    )
    .execute(&mut *connection)
    .await?;
    sqlx::query("DROP TABLE ideas_old").execute(&mut *connection).await?;

    Ok(())
}

async fn table_has_column(connection: &mut SqliteConnection, table: &str, column: &str) -> Result<bool, AppError> {
    let query = format!("PRAGMA table_info({table})");
    let rows = sqlx::query(&query).fetch_all(&mut *connection).await?;
    Ok(rows.iter().any(|row| row.try_get::<String, _>(1).is_ok_and(|name| name == column)))
}
