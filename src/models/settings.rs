use crate::error::AppError;
use crate::models::common::{new_id, timestamp};
use sqlx::SqliteConnection;
use tabled::Tabled;

#[derive(Debug, sqlx::FromRow, Tabled)]
#[expect(dead_code, reason = "Some fields are only shown in detail views")]
pub struct Setting {
    #[tabled(skip)]
    pub id: String,
    pub key: String,
    pub value: String,
    pub r#type: String,
    #[tabled(skip)]
    pub properties: Option<String>,
    #[tabled(skip)]
    pub created_at: String,
    #[tabled(skip)]
    pub updated_at: String,
}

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

pub async fn list(connection: &mut SqliteConnection) -> Result<Vec<Setting>, AppError> {
    let rows =
        sqlx::query_as::<_, Setting>("SELECT * FROM settings ORDER BY key ASC").fetch_all(&mut *connection).await?;
    Ok(rows)
}
