use crate::error::AppError;
use crate::models::common::{date_or_default, new_id, timestamp, validate_due_range};
use rusqlite::{Connection, OptionalExtension, params};

pub struct MilestoneAddInput<'a> {
    pub goal_id: &'a str,
    pub title: &'a str,
    pub success_criteria: &'a str,
    pub due: Option<String>,
}

pub fn add_milestone(connection: &Connection, input: MilestoneAddInput<'_>) -> Result<(), AppError> {
    ensure_goal_exists(connection, input.goal_id)?;
    let due_date = date_or_default(input.due, 14)?;
    validate_due_range(due_date, 14, 28, "milestone due date must be within 14..=28 days")?;
    let now = timestamp();
    connection.execute(
        "INSERT INTO milestones (id,goal_id,title,description,success_criteria,due_date,completed_date,target_value,target_units,status,notes,created_at,updated_at)
         VALUES (?1,?2,?3,'',?4,?5,NULL,NULL,NULL,'BACKLOG','',?6,?6)",
        params![
            new_id(),
            input.goal_id,
            input.title,
            input.success_criteria,
            due_date.to_string(),
            now
        ],
    )?;
    Ok(())
}

pub fn complete_milestone(connection: &Connection, id: &str) -> Result<(), AppError> {
    connection.execute(
        "UPDATE milestones SET status='COMPLETED', completed_date=?1, updated_at=?1 WHERE id=?2",
        params![timestamp(), id],
    )?;
    Ok(())
}

pub fn ensure_milestone_exists(connection: &Connection, milestone_id: &str) -> Result<(), AppError> {
    let exists =
        connection.query_row("SELECT id FROM milestones WHERE id=?1", params![milestone_id], |_| Ok(())).optional()?;
    if exists.is_none() {
        return Err(AppError::InvalidInput("milestone_id does not exist"));
    }
    Ok(())
}

pub fn ensure_goal_exists(connection: &Connection, goal_id: &str) -> Result<(), AppError> {
    let exists = connection.query_row("SELECT id FROM goals WHERE id=?1", params![goal_id], |_| Ok(())).optional()?;
    if exists.is_none() {
        return Err(AppError::InvalidInput("goal_id does not exist"));
    }
    Ok(())
}

pub fn delete_milestone(connection: &Connection, id: &str) -> Result<(), AppError> {
    connection.execute("DELETE FROM milestones WHERE id=?1", params![id])?;
    Ok(())
}
