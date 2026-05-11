use crate::error::AppError;
use crate::models::common::{date_or_default, new_id, timestamp, validate_due_range};
use rusqlite::{Connection, params};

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
