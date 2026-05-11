use crate::error::AppError;
use crate::models::common::{new_id, timestamp};
use rusqlite::{Connection, params};

pub fn add_idea(connection: &Connection, title: &str) -> Result<(), AppError> {
    let now = timestamp();
    connection.execute(
        "INSERT INTO ideas (id,title,description,success_criteria,target_value,target_units,status,notes,created_at,updated_at)
         VALUES (?1,?2,'',NULL,NULL,NULL,'ACTIVE','',?3,?3)",
        params![new_id(), title, now],
    )?;
    Ok(())
}

pub fn archive_idea(connection: &Connection, id: &str) -> Result<(), AppError> {
    connection.execute("UPDATE ideas SET status='ARCHIVED', updated_at=?1 WHERE id=?2", params![timestamp(), id])?;
    Ok(())
}

pub fn delete_idea(connection: &Connection, id: &str) -> Result<(), AppError> {
    connection.execute("DELETE FROM ideas WHERE id=?1", params![id])?;
    Ok(())
}
