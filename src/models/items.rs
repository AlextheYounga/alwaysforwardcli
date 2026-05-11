use crate::error::AppError;
use crate::models::common::{date_or_default, new_id, timestamp, validate_due_range};
use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, params};

pub struct ActionAddInput<'a> {
    pub goal_id: &'a str,
    pub milestone_id: Option<&'a str>,
    pub title: &'a str,
    pub due: Option<String>,
}

pub fn add_goal(connection: &Connection, title: &str, due: Option<String>) -> Result<(), AppError> {
    let active_count: i64 =
        connection.query_row("SELECT COUNT(*) FROM goals WHERE status='ACTIVE'", [], |row| row.get(0))?;
    if active_count >= 3 {
        return Err(AppError::InvalidInput("at most 3 active goals are allowed"));
    }

    let due_date = date_or_default(due, 90)?;
    validate_due_range(due_date, 0, 90, "goal due date must be within 0..=90 days")?;

    let now = timestamp();
    connection.execute(
        "INSERT INTO goals (id,title,description,due_date,completed_date,target_value,target_units,status,notes,created_at,updated_at)
         VALUES (?1,?2,'',?3,NULL,NULL,NULL,'ACTIVE','',?4,?4)",
        params![new_id(), title, due_date.to_string(), now],
    )?;
    Ok(())
}

pub fn add_milestone(connection: &Connection, goal_id: &str, title: &str, due: Option<String>) -> Result<(), AppError> {
    ensure_goal_exists(connection, goal_id)?;
    let due_date = date_or_default(due, 14)?;
    validate_due_range(due_date, 14, 28, "milestone due date must be within 14..=28 days")?;
    let now = timestamp();
    connection.execute(
        "INSERT INTO milestones (id,goal_id,title,description,due_date,completed_date,target_value,target_units,status,notes,created_at,updated_at)
         VALUES (?1,?2,?3,'',?4,NULL,NULL,NULL,'BACKLOG','',?5,?5)",
        params![new_id(), goal_id, title, due_date.to_string(), now],
    )?;
    Ok(())
}

pub fn add_action(connection: &Connection, input: ActionAddInput<'_>) -> Result<(), AppError> {
    ensure_goal_exists(connection, input.goal_id)?;
    if let Some(milestone) = input.milestone_id {
        ensure_milestone_exists(connection, milestone)?;
    }
    let due_date = date_or_default(input.due, 3)?;
    validate_due_range(due_date, 1, 3, "action due date must be within 1..=3 days")?;
    let now = timestamp();
    connection.execute(
        "INSERT INTO actions (id,goal_id,milestone_id,title,description,due_date,completed_date,target_value,target_units,status,notes,created_at,updated_at)
         VALUES (?1,?2,?3,?4,'',?5,NULL,NULL,NULL,'BACKLOG','',?6,?6)",
        params![
            new_id(),
            input.goal_id,
            input.milestone_id,
            input.title,
            due_date.to_string(),
            now
        ],
    )?;
    Ok(())
}

pub fn add_burn(connection: &Connection, title: &str, due: Option<String>) -> Result<(), AppError> {
    let due_date = date_or_default(due, 1)?;
    validate_due_range(due_date, 0, 3, "burn due date must be within 0..=3 days")?;
    let now = timestamp();
    connection.execute(
        "INSERT INTO burns (id,title,description,due_date,completed_date,target_value,target_units,status,notes,created_at,updated_at)
         VALUES (?1,?2,'',?3,NULL,NULL,NULL,'BACKLOG','',?4,?4)",
        params![new_id(), title, due_date.to_string(), now],
    )?;
    Ok(())
}

pub fn add_idea(connection: &Connection, title: &str) -> Result<(), AppError> {
    let now = timestamp();
    connection.execute(
        "INSERT INTO ideas (id,title,description,target_value,target_units,status,notes,created_at,updated_at)
         VALUES (?1,?2,'',NULL,NULL,'ACTIVE','',?3,?3)",
        params![new_id(), title, now],
    )?;
    Ok(())
}

pub fn complete_by_id(connection: &Connection, table: &str, id: &str) -> Result<(), AppError> {
    let now = Utc::now().to_rfc3339();
    let statement = format!("UPDATE {table} SET status='COMPLETED', completed_date=?1, updated_at=?1 WHERE id=?2");
    connection.execute(statement.as_str(), params![now, id])?;
    Ok(())
}

pub fn archive_idea(connection: &Connection, id: &str) -> Result<(), AppError> {
    connection.execute("UPDATE ideas SET status='ARCHIVED', updated_at=?1 WHERE id=?2", params![timestamp(), id])?;
    Ok(())
}

fn ensure_goal_exists(connection: &Connection, goal_id: &str) -> Result<(), AppError> {
    let exists = connection.query_row("SELECT id FROM goals WHERE id=?1", params![goal_id], |_| Ok(())).optional()?;
    if exists.is_none() {
        return Err(AppError::InvalidInput("goal_id does not exist"));
    }
    Ok(())
}

fn ensure_milestone_exists(connection: &Connection, milestone_id: &str) -> Result<(), AppError> {
    let exists =
        connection.query_row("SELECT id FROM milestones WHERE id=?1", params![milestone_id], |_| Ok(())).optional()?;
    if exists.is_none() {
        return Err(AppError::InvalidInput("milestone_id does not exist"));
    }
    Ok(())
}
