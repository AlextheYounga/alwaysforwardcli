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

pub struct ActionUpdateInput<'a> {
    pub id: &'a str,
    pub title: Option<String>,
    pub description: Option<String>,
    pub success_criteria: Option<String>,
    pub due: Option<String>,
    pub target_value: Option<f64>,
    pub target_units: Option<String>,
    pub status: Option<String>,
    pub notes: Option<String>,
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

pub fn update_action(connection: &Connection, input: ActionUpdateInput<'_>) -> Result<(), AppError> {
    let due_date = if let Some(due) = input.due {
        let parsed = date_or_default(Some(due), 3)?;
        validate_due_range(parsed, 1, 3, "action due date must be within 1..=3 days")?;
        Some(parsed.to_string())
    } else {
        None
    };

    connection.execute(
        "UPDATE actions
         SET title=COALESCE(?1,title),
             description=COALESCE(?2,description),
             success_criteria=COALESCE(?3,success_criteria),
             due_date=COALESCE(?4,due_date),
             target_value=COALESCE(?5,target_value),
             target_units=COALESCE(?6,target_units),
             status=COALESCE(?7,status),
             notes=COALESCE(?8,notes),
             updated_at=?9
         WHERE id=?10",
        params![
            input.title,
            input.description,
            input.success_criteria,
            due_date,
            input.target_value,
            input.target_units,
            input.status,
            input.notes,
            timestamp(),
            input.id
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
