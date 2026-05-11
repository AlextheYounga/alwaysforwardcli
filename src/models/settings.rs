use crate::error::AppError;
use crate::models::common::{new_id, timestamp};
use sqlx::{Row, SqliteConnection};

pub async fn set_setting(
    connection: &mut SqliteConnection,
    key: &str,
    value: &str,
    value_type: &str,
) -> Result<(), AppError> {
    let now = timestamp();
    sqlx::query(
        "INSERT INTO settings (id,key,value,type,properties,created_at,updated_at)
         VALUES (?1,?2,?3,?4,NULL,?5,?5)
         ON CONFLICT(key) DO UPDATE SET value=excluded.value, type=excluded.type, updated_at=excluded.updated_at",
    )
    .bind(new_id())
    .bind(key)
    .bind(value)
    .bind(value_type)
    .bind(now)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

pub async fn delete_setting(connection: &mut SqliteConnection, key: &str) -> Result<(), AppError> {
    sqlx::query("DELETE FROM settings WHERE key=?1").bind(key).execute(&mut *connection).await?;
    Ok(())
}

pub async fn list(connection: &mut SqliteConnection) -> Result<Vec<(String, String, String)>, AppError> {
    let rows =
        sqlx::query("SELECT key, value, type FROM settings ORDER BY key ASC").fetch_all(&mut *connection).await?;

    let settings = rows
        .into_iter()
        .map(|row| {
            let key = row.get::<String, _>(0);
            let value = row.get::<String, _>(1);
            let value_type = row.get::<String, _>(2);
            (key, value, value_type)
        })
        .collect();

    Ok(settings)
}
