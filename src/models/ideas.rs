use crate::error::AppError;
use crate::models::common::{new_id, timestamp};
use sqlx::SqliteConnection;
use tabled::Tabled;

#[derive(Debug, sqlx::FromRow, Tabled)]
pub struct Idea {
    pub id: String,
    pub title: String,
    #[tabled(skip)]
    pub description: String,
    pub status: String,
    #[tabled(skip)]
    pub notes: String,
    #[tabled(skip)]
    pub created_at: String,
    #[tabled(skip)]
    pub updated_at: String,
}

pub struct IdeaUpdateInput<'a> {
    pub id: &'a str,
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
    pub notes: Option<String>,
}

pub struct IdeaAddInput<'a> {
    pub title: &'a str,
    pub description: Option<String>,
    pub status: Option<String>,
    pub notes: Option<String>,
}

pub async fn add_idea(connection: &mut SqliteConnection, input: IdeaAddInput<'_>) -> Result<String, AppError> {
    let id = new_id();
    let now = timestamp();
    sqlx::query(
        "INSERT INTO ideas (id,title,description,status,notes,created_at,updated_at)
         VALUES (?1,?2,?3,?4,?5,?6,?6)",
    )
    .bind(&id)
    .bind(input.title)
    .bind(input.description.unwrap_or_default())
    .bind(input.status.unwrap_or_else(|| "ACTIVE".to_string()))
    .bind(input.notes.unwrap_or_default())
    .bind(now)
    .execute(&mut *connection)
    .await?;
    Ok(id)
}

pub async fn list(connection: &mut SqliteConnection) -> Result<Vec<Idea>, AppError> {
    let rows =
        sqlx::query_as::<_, Idea>("SELECT * FROM ideas ORDER BY created_at DESC").fetch_all(&mut *connection).await?;
    Ok(rows)
}

pub async fn get_idea(connection: &mut SqliteConnection, id: &str) -> Result<Idea, AppError> {
    let idea = sqlx::query_as::<_, Idea>("SELECT * FROM ideas WHERE id = ?1")
        .bind(id)
        .fetch_optional(&mut *connection)
        .await?;
    idea.ok_or_else(|| AppError::InvalidInput(format!("Idea with ID {id} not found")))
}

pub async fn update_idea(connection: &mut SqliteConnection, input: IdeaUpdateInput<'_>) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE ideas
         SET title=COALESCE(?1,title),
              description=COALESCE(?2,description),
              status=COALESCE(?3,status),
              notes=COALESCE(?4,notes),
              updated_at=?5
         WHERE id=?6",
    )
    .bind(input.title)
    .bind(input.description)
    .bind(input.status)
    .bind(input.notes)
    .bind(timestamp())
    .bind(input.id)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

pub async fn archive_idea(connection: &mut SqliteConnection, id: &str) -> Result<(), AppError> {
    sqlx::query("UPDATE ideas SET status='ARCHIVED', updated_at=?1 WHERE id=?2")
        .bind(timestamp())
        .bind(id)
        .execute(&mut *connection)
        .await?;
    Ok(())
}

pub async fn delete_idea(connection: &mut SqliteConnection, id: &str) -> Result<(), AppError> {
    sqlx::query("DELETE FROM ideas WHERE id=?1").bind(id).execute(&mut *connection).await?;
    Ok(())
}
