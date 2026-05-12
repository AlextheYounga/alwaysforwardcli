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
    #[tabled(skip)]
    pub success_criteria: Option<String>,
    #[tabled(skip)]
    pub target_value: Option<f64>,
    #[tabled(skip)]
    pub target_units: Option<String>,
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
    pub success_criteria: Option<String>,
    pub target_value: Option<f64>,
    pub target_units: Option<String>,
    pub status: Option<String>,
    pub notes: Option<String>,
}

pub async fn add_idea(connection: &mut SqliteConnection, title: &str, success_criteria: &str) -> Result<(), AppError> {
    let now = timestamp();
    sqlx::query(
        "INSERT INTO ideas (id,title,description,success_criteria,target_value,target_units,status,notes,created_at,updated_at)
         VALUES (?1,?2,'',?3,NULL,NULL,'ACTIVE','',?4,?4)",
    )
    .bind(new_id())
    .bind(title)
    .bind(success_criteria)
    .bind(now)
    .execute(&mut *connection)
    .await?;
    Ok(())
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
             success_criteria=COALESCE(?3,success_criteria),
             target_value=COALESCE(?4,target_value),
             target_units=COALESCE(?5,target_units),
             status=COALESCE(?6,status),
             notes=COALESCE(?7,notes),
             updated_at=?8
         WHERE id=?9",
    )
    .bind(input.title)
    .bind(input.description)
    .bind(input.success_criteria)
    .bind(input.target_value)
    .bind(input.target_units)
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
