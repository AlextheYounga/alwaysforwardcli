use crate::error::AppError;
use crate::models::common::{date_or_default, new_id, timestamp, validate_due_range};
use chrono::Utc;
use rusqlite::{Connection, params};

pub struct GoalUpdateInput<'a> {
    pub id: &'a str,
    pub title: Option<String>,
    pub description: Option<String>,
    pub success_criteria: Option<String>,
    pub target_value: Option<f64>,
    pub target_units: Option<String>,
    pub status: Option<String>,
    pub notes: Option<String>,
}

pub fn add_goal(
    connection: &Connection,
    title: &str,
    success_criteria: &str,
    due: Option<String>,
) -> Result<(), AppError> {
    let active_count: i64 =
        connection.query_row("SELECT COUNT(*) FROM goals WHERE status='ACTIVE'", [], |row| row.get(0))?;
    if active_count >= 3 {
        return Err(AppError::InvalidInput("at most 3 active goals are allowed"));
    }

    let due_date = date_or_default(due, 90)?;
    validate_due_range(due_date, 0, 90, "goal due date must be within 0..=90 days")?;

    let now = timestamp();
    connection.execute(
        "INSERT INTO goals (id,title,description,success_criteria,due_date,completed_date,target_value,target_units,status,notes,created_at,updated_at)
         VALUES (?1,?2,'',?3,?4,NULL,NULL,NULL,'ACTIVE','',?5,?5)",
        params![new_id(), title, success_criteria, due_date.to_string(), now],
    )?;
    Ok(())
}

pub fn update_goal(connection: &Connection, input: GoalUpdateInput<'_>) -> Result<(), AppError> {
    connection.execute(
        "UPDATE goals
         SET title=COALESCE(?1,title),
             description=COALESCE(?2,description),
             success_criteria=COALESCE(?3,success_criteria),
             target_value=COALESCE(?4,target_value),
             target_units=COALESCE(?5,target_units),
             status=COALESCE(?6,status),
             notes=COALESCE(?7,notes),
             updated_at=?8
         WHERE id=?9",
        params![
            input.title,
            input.description,
            input.success_criteria,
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

pub fn complete_goal(connection: &Connection, id: &str) -> Result<(), AppError> {
    let now = Utc::now().to_rfc3339();
    connection.execute(
        "UPDATE goals SET status='COMPLETED', completed_date=?1, updated_at=?1 WHERE id=?2",
        params![now, id],
    )?;
    Ok(())
}

pub fn delete_goal(connection: &Connection, id: &str) -> Result<(), AppError> {
    connection.execute("DELETE FROM goals WHERE id=?1", params![id])?;
    Ok(())
}
