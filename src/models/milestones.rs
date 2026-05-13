use crate::error::AppError;
use crate::models::common::{date_or_default, new_id, normalize_priority, timestamp, validate_due_range};
use sqlx::SqliteConnection;
use tabled::Tabled;

#[derive(Debug, sqlx::FromRow, Tabled)]
pub struct Milestone {
    pub id: String,
    #[tabled(skip)]
    pub goal_id: String,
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

pub struct MilestoneAddInput<'a> {
    pub goal_id: &'a str,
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

pub struct MilestoneUpdateInput<'a> {
    pub id: &'a str,
    pub title: Option<String>,
    pub description: Option<String>,
    pub success_criteria: Option<String>,
    pub due: Option<String>,
    pub target_value: Option<f64>,
    pub target_units: Option<String>,
    pub status: Option<String>,
    pub priority: Option<String>,
    pub notes: Option<String>,
}

pub async fn add_milestone(
    connection: &mut SqliteConnection,
    input: MilestoneAddInput<'_>,
) -> Result<String, AppError> {
    ensure_goal_exists(connection, input.goal_id).await?;
    let due_date = date_or_default(input.due, 14)?;
    validate_due_range(due_date, 14, 28, "milestone due date must be within 14..=28 days")?;
    let priority = normalize_priority(input.priority)?;
    let status = input.status.unwrap_or_else(|| "BACKLOG".to_string());
    let id = new_id();
    let now = timestamp();
    sqlx::query(
        "INSERT INTO milestones (id,goal_id,title,description,success_criteria,due_date,completed_date,target_value,target_units,status,priority,notes,created_at,updated_at)
         VALUES (?1,?2,?3,?4,?5,?6,NULL,?7,?8,?9,?10,?11,?12,?12)",
    )
    .bind(&id)
    .bind(input.goal_id)
    .bind(input.title)
    .bind(input.description.unwrap_or_default())
    .bind(input.success_criteria)
    .bind(due_date.to_string())
    .bind(input.target_value)
    .bind(input.target_units)
    .bind(status)
    .bind(priority)
    .bind(input.notes.unwrap_or_default())
    .bind(now)
    .execute(&mut *connection)
    .await?;
    Ok(id)
}

pub async fn list(connection: &mut SqliteConnection) -> Result<Vec<Milestone>, AppError> {
    let rows = sqlx::query_as::<_, Milestone>("SELECT * FROM milestones ORDER BY created_at DESC")
        .fetch_all(&mut *connection)
        .await?;
    Ok(rows)
}

pub async fn get_milestone(connection: &mut SqliteConnection, id: &str) -> Result<Milestone, AppError> {
    let milestone = sqlx::query_as::<_, Milestone>("SELECT * FROM milestones WHERE id = ?1")
        .bind(id)
        .fetch_optional(&mut *connection)
        .await?;
    milestone.ok_or_else(|| AppError::InvalidInput(format!("Milestone with ID {id} not found")))
}

pub async fn update_milestone(
    connection: &mut SqliteConnection,
    input: MilestoneUpdateInput<'_>,
) -> Result<(), AppError> {
    if let Some(priority) = input.priority.as_deref()
        && priority != "LOW"
        && priority != "MEDIUM"
        && priority != "HIGH"
    {
        return Err(AppError::InvalidInput("priority must be one of LOW, MEDIUM, HIGH".to_string()));
    }

    let due_date = if let Some(due) = input.due {
        let parsed = date_or_default(Some(due), 14)?;
        validate_due_range(parsed, 14, 28, "milestone due date must be within 14..=28 days")?;
        Some(parsed.to_string())
    } else {
        None
    };

    sqlx::query(
        "UPDATE milestones
         SET title=COALESCE(?1,title),
             description=COALESCE(?2,description),
             success_criteria=COALESCE(?3,success_criteria),
             due_date=COALESCE(?4,due_date),
             target_value=COALESCE(?5,target_value),
              target_units=COALESCE(?6,target_units),
              status=COALESCE(?7,status),
              priority=COALESCE(?8,priority),
              notes=COALESCE(?9,notes),
              updated_at=?10
         WHERE id=?11",
    )
    .bind(input.title)
    .bind(input.description)
    .bind(input.success_criteria)
    .bind(due_date)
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

pub async fn complete_milestone(connection: &mut SqliteConnection, id: &str) -> Result<(), AppError> {
    sqlx::query("UPDATE milestones SET status='COMPLETED', completed_date=?1, updated_at=?1 WHERE id=?2")
        .bind(timestamp())
        .bind(id)
        .execute(&mut *connection)
        .await?;
    Ok(())
}

pub async fn ensure_milestone_exists(connection: &mut SqliteConnection, milestone_id: &str) -> Result<(), AppError> {
    let exists = sqlx::query_scalar::<_, String>("SELECT id FROM milestones WHERE id=?1")
        .bind(milestone_id)
        .fetch_optional(&mut *connection)
        .await?;
    if exists.is_none() {
        return Err(AppError::InvalidInput("milestone_id does not exist".to_string()));
    }
    Ok(())
}

pub async fn ensure_goal_exists(connection: &mut SqliteConnection, goal_id: &str) -> Result<(), AppError> {
    let exists = sqlx::query_scalar::<_, String>("SELECT id FROM goals WHERE id=?1")
        .bind(goal_id)
        .fetch_optional(&mut *connection)
        .await?;
    if exists.is_none() {
        return Err(AppError::InvalidInput("goal_id does not exist".to_string()));
    }
    Ok(())
}

pub async fn delete_milestone(connection: &mut SqliteConnection, id: &str) -> Result<(), AppError> {
    sqlx::query("DELETE FROM milestones WHERE id=?1").bind(id).execute(&mut *connection).await?;
    Ok(())
}
