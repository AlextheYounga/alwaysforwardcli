use crate::error::AppError;
use crate::models::common::{date_or_default, new_id, normalize_priority, timestamp, validate_due_range};
use chrono::Utc;
use sqlx::SqliteConnection;
use tabled::Tabled;

#[derive(Debug, sqlx::FromRow, Tabled)]
pub struct Goal {
    pub id: String,
    pub title: String,
    #[tabled(skip)]
    pub description: String,
    #[tabled(skip)]
    pub success_criteria: String,
    pub due_date: String,
    #[tabled(skip)]
    pub completed_date: Option<String>,
    #[tabled(skip)]
    pub target_value: Option<f64>,
    #[tabled(skip)]
    pub target_units: Option<String>,
    pub status: String,
    pub priority: String,
    #[tabled(skip)]
    pub notes: String,
    #[tabled(skip)]
    pub created_at: String,
    #[tabled(skip)]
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
    pub priority: Option<String>,
    pub notes: Option<String>,
}

pub struct GoalAddInput<'a> {
    pub title: &'a str,
    pub description: Option<String>,
    pub success_criteria: String,
    pub due: Option<String>,
    pub target_value: Option<f64>,
    pub target_units: Option<String>,
    pub status: Option<String>,
    pub notes: Option<String>,
    pub priority: Option<String>,
}

pub async fn add_goal(connection: &mut SqliteConnection, input: GoalAddInput<'_>) -> Result<String, AppError> {
    let status = input.status.unwrap_or_else(|| "ACTIVE".to_string());
    if status == "ACTIVE" {
        let active_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM goals WHERE status='ACTIVE'").fetch_one(&mut *connection).await?;
        if active_count >= 3 {
            return Err(AppError::InvalidInput("at most 3 active goals are allowed".to_string()));
        }
    }

    let due_date = date_or_default(input.due, 90)?;
    validate_due_range(due_date, 0, 90, "goal due date must be within 0..=90 days")?;
    let normalized_priority = normalize_priority(input.priority)?;

    let id = new_id();
    let now = timestamp();
    sqlx::query(
        "INSERT INTO goals (id,title,description,success_criteria,due_date,completed_date,target_value,target_units,status,priority,notes,created_at,updated_at)
         VALUES (?1,?2,?3,?4,?5,NULL,?6,?7,?8,?9,?10,?11,?11)",
    )
    .bind(&id)
    .bind(input.title)
    .bind(input.description.unwrap_or_default())
    .bind(input.success_criteria)
    .bind(due_date.to_string())
    .bind(input.target_value)
    .bind(input.target_units)
    .bind(status)
    .bind(normalized_priority)
    .bind(input.notes.unwrap_or_default())
    .bind(now)
    .execute(&mut *connection)
    .await?;
    Ok(id)
}

pub async fn list(connection: &mut SqliteConnection) -> Result<Vec<Goal>, AppError> {
    let rows =
        sqlx::query_as::<_, Goal>("SELECT * FROM goals ORDER BY created_at DESC").fetch_all(&mut *connection).await?;
    Ok(rows)
}

pub async fn get_goal(connection: &mut SqliteConnection, id: &str) -> Result<Goal, AppError> {
    let goal = sqlx::query_as::<_, Goal>("SELECT * FROM goals WHERE id = ?1")
        .bind(id)
        .fetch_optional(&mut *connection)
        .await?;
    goal.ok_or_else(|| AppError::InvalidInput(format!("Goal with ID {id} not found")))
}

pub async fn update_goal(connection: &mut SqliteConnection, input: GoalUpdateInput<'_>) -> Result<(), AppError> {
    if let Some(priority) = input.priority.as_deref()
        && priority != "LOW"
        && priority != "MEDIUM"
        && priority != "HIGH"
    {
        return Err(AppError::InvalidInput("priority must be one of LOW, MEDIUM, HIGH".to_string()));
    }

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
                return Err(AppError::InvalidInput("at most 3 active goals are allowed".to_string()));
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
              priority=COALESCE(?7,priority),
              notes=COALESCE(?8,notes),
              updated_at=?9
         WHERE id=?10",
    )
    .bind(input.title)
    .bind(input.description)
    .bind(input.success_criteria)
    .bind(input.target_value)
    .bind(input.target_units)
    .bind(input.status)
    .bind(input.priority)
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
