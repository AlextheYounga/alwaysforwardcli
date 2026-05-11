use crate::error::AppError;
use crate::models::common::{date_or_default, new_id, timestamp, validate_due_range};
use chrono::Utc;
use sqlx::SqliteConnection;

#[derive(Debug, sqlx::FromRow)]
pub struct Goal {
    pub id: String,
    pub title: String,
    pub description: String,
    pub success_criteria: String,
    pub due_date: String,
    pub completed_date: Option<String>,
    pub target_value: Option<f64>,
    pub target_units: Option<String>,
    pub status: String,
    pub notes: String,
    pub created_at: String,
    pub updated_at: String,
}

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

pub async fn add_goal(
    connection: &mut SqliteConnection,
    title: &str,
    success_criteria: &str,
    due: Option<String>,
) -> Result<(), AppError> {
    let active_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM goals WHERE status='ACTIVE'").fetch_one(&mut *connection).await?;
    if active_count >= 3 {
        return Err(AppError::InvalidInput("at most 3 active goals are allowed"));
    }

    let due_date = date_or_default(due, 90)?;
    validate_due_range(due_date, 0, 90, "goal due date must be within 0..=90 days")?;

    let now = timestamp();
    sqlx::query(
        "INSERT INTO goals (id,title,description,success_criteria,due_date,completed_date,target_value,target_units,status,notes,created_at,updated_at)
         VALUES (?1,?2,'',?3,?4,NULL,NULL,NULL,'ACTIVE','',?5,?5)",
    )
    .bind(new_id())
    .bind(title)
    .bind(success_criteria)
    .bind(due_date.to_string())
    .bind(now)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

pub async fn list(connection: &mut SqliteConnection) -> Result<Vec<Goal>, AppError> {
    let rows =
        sqlx::query_as::<_, Goal>("SELECT * FROM goals ORDER BY created_at DESC").fetch_all(&mut *connection).await?;
    Ok(rows)
}

pub async fn update_goal(connection: &mut SqliteConnection, input: GoalUpdateInput<'_>) -> Result<(), AppError> {
    if input.status.as_deref() == Some("ACTIVE") {
        let current_status = sqlx::query_scalar::<_, String>("SELECT status FROM goals WHERE id=?1")
            .bind(input.id)
            .fetch_one(&mut *connection)
            .await?;
        if current_status != "ACTIVE" {
            let active_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM goals WHERE status='ACTIVE'")
                .fetch_one(&mut *connection)
                .await?;
            if active_count >= 3 {
                return Err(AppError::InvalidInput("at most 3 active goals are allowed"));
            }
        }
    }

    sqlx::query(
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

pub async fn complete_goal(connection: &mut SqliteConnection, id: &str) -> Result<(), AppError> {
    let now = Utc::now().to_rfc3339();
    sqlx::query("UPDATE goals SET status='COMPLETED', completed_date=?1, updated_at=?1 WHERE id=?2")
        .bind(now)
        .bind(id)
        .execute(&mut *connection)
        .await?;
    Ok(())
}

pub async fn delete_goal(connection: &mut SqliteConnection, id: &str) -> Result<(), AppError> {
    sqlx::query("DELETE FROM goals WHERE id=?1").bind(id).execute(&mut *connection).await?;
    Ok(())
}
