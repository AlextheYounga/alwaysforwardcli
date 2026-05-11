use crate::error::AppError;
use crate::models::common::{new_id, timestamp};
use rusqlite::{Connection, params};

pub struct IdeaUpdateInput<'a> {
    pub id: &'a str,
    pub title: Option<String>,
    pub description: Option<String>,
    pub success_criteria: Option<String>,
    pub target_value: Option<f64>,
    pub target_units: Option<String>,
    pub status: Option<String>,
    pub notes: Option<String>,
}

pub fn add_idea(connection: &Connection, title: &str) -> Result<(), AppError> {
    let now = timestamp();
    connection.execute(
        "INSERT INTO ideas (id,title,description,success_criteria,target_value,target_units,status,notes,created_at,updated_at)
         VALUES (?1,?2,'',NULL,NULL,NULL,'ACTIVE','',?3,?3)",
        params![new_id(), title, now],
    )?;
    Ok(())
}

pub fn update_idea(connection: &Connection, input: IdeaUpdateInput<'_>) -> Result<(), AppError> {
    connection.execute(
        "UPDATE ideas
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

pub fn archive_idea(connection: &Connection, id: &str) -> Result<(), AppError> {
    connection.execute("UPDATE ideas SET status='ARCHIVED', updated_at=?1 WHERE id=?2", params![timestamp(), id])?;
    Ok(())
}

pub fn delete_idea(connection: &Connection, id: &str) -> Result<(), AppError> {
    connection.execute("DELETE FROM ideas WHERE id=?1", params![id])?;
    Ok(())
}
