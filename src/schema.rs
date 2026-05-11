use crate::error::AppError;
use sqlx::SqliteConnection;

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
    notes TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ideas (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT,
    success_criteria TEXT,
    target_value REAL,
    target_units TEXT,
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
);";

pub async fn ensure_schema(connection: &mut SqliteConnection) -> Result<(), AppError> {
    sqlx::raw_sql(SCHEMA_SQL).execute(connection).await?;
    Ok(())
}
