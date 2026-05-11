use crate::error::AppError;
use crate::models::common::{new_id, timestamp};
use rusqlite::{Connection, params};

pub fn set_setting(connection: &Connection, key: &str, value: &str, value_type: &str) -> Result<(), AppError> {
    let now = timestamp();
    connection.execute(
        "INSERT INTO settings (id,key,value,type,properties,created_at,updated_at)
         VALUES (?1,?2,?3,?4,NULL,?5,?5)
         ON CONFLICT(key) DO UPDATE SET value=excluded.value, type=excluded.type, updated_at=excluded.updated_at",
        params![new_id(), key, value, value_type, now],
    )?;
    Ok(())
}

pub fn delete_setting(connection: &Connection, key: &str) -> Result<(), AppError> {
    connection.execute("DELETE FROM settings WHERE key=?1", params![key])?;
    Ok(())
}

pub fn list(connection: &Connection) -> Result<Vec<(String, String, String)>, AppError> {
    let mut statement = connection.prepare("SELECT key, value, type FROM settings ORDER BY key ASC")?;
    let rows = statement.query_map([], |row| {
        let key: String = row.get(0)?;
        let value: String = row.get(1)?;
        let value_type: String = row.get(2)?;
        Ok((key, value, value_type))
    })?;

    let mut settings = Vec::new();
    for row in rows {
        settings.push(row?);
    }
    Ok(settings)
}
