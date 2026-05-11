use crate::error::AppError;
use crate::models::common::{date_or_default, new_id, timestamp, validate_due_range};
use crate::models::milestones::{ensure_goal_exists, ensure_milestone_exists};
use rusqlite::{Connection, params};

pub struct ActionAddInput<'a> {
    pub goal_id: &'a str,
    pub milestone_id: Option<&'a str>,
    pub title: &'a str,
    pub success_criteria: &'a str,
    pub due: Option<String>,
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
        "INSERT INTO actions (id,goal_id,milestone_id,title,description,success_criteria,due_date,completed_date,target_value,target_units,status,notes,created_at,updated_at)
         VALUES (?1,?2,?3,?4,'',?5,?6,NULL,NULL,NULL,'BACKLOG','',?7,?7)",
        params![
            new_id(),
            input.goal_id,
            input.milestone_id,
            input.title,
            input.success_criteria,
            due_date.to_string(),
            now
        ],
    )?;
    Ok(())
}

pub fn complete_action(connection: &Connection, id: &str) -> Result<(), AppError> {
    connection.execute(
        "UPDATE actions SET status='COMPLETED', completed_date=?1, updated_at=?1 WHERE id=?2",
        params![timestamp(), id],
    )?;
    Ok(())
}

pub fn delete_action(connection: &Connection, id: &str) -> Result<(), AppError> {
    connection.execute("DELETE FROM actions WHERE id=?1", params![id])?;
    Ok(())
}
