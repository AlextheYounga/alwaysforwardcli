use crate::error::AppError;
use crate::models::common::{date_or_default, new_id, timestamp, validate_due_range};
use rusqlite::{Connection, params};

pub struct BurnUpdateInput<'a> {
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

pub fn add_burn(connection: &Connection, title: &str, due: Option<String>) -> Result<(), AppError> {
    let due_date = date_or_default(due, 1)?;
    validate_due_range(due_date, 0, 3, "burn due date must be within 0..=3 days")?;
    let now = timestamp();
    connection.execute(
        "INSERT INTO burns (id,title,description,success_criteria,due_date,completed_date,target_value,target_units,status,notes,created_at,updated_at)
         VALUES (?1,?2,'',NULL,?3,NULL,NULL,NULL,'BACKLOG','',?4,?4)",
        params![new_id(), title, due_date.to_string(), now],
    )?;
    Ok(())
}

pub fn update_burn(connection: &Connection, input: BurnUpdateInput<'_>) -> Result<(), AppError> {
    let due_date = if let Some(due) = input.due {
        let parsed = date_or_default(Some(due), 1)?;
        validate_due_range(parsed, 0, 3, "burn due date must be within 0..=3 days")?;
        Some(parsed.to_string())
    } else {
        None
    };

    connection.execute(
        "UPDATE burns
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

pub fn complete_burn(connection: &Connection, id: &str) -> Result<(), AppError> {
    connection.execute(
        "UPDATE burns SET status='COMPLETED', completed_date=?1, updated_at=?1 WHERE id=?2",
        params![timestamp(), id],
    )?;
    Ok(())
}

pub fn delete_burn(connection: &Connection, id: &str) -> Result<(), AppError> {
    connection.execute("DELETE FROM burns WHERE id=?1", params![id])?;
    Ok(())
}
