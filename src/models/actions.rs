use crate::error::AppError;
use crate::models::common::{
    date_or_default, display_optional_f64, display_optional_string, new_id, normalize_priority, timestamp,
    validate_due_range,
};
use crate::models::milestones::{ensure_goal_exists, ensure_milestone_exists};
use sqlx::SqliteConnection;
use tabled::Tabled;

#[derive(Debug, sqlx::FromRow)]
pub struct Action {
    pub id: String,
    pub goal_id: String,
    pub milestone_id: Option<String>,
    pub title: String,
    pub description: String,
    pub success_criteria: String,
    pub due_date: String,
    pub target_value: Option<f64>,
    pub target_units: Option<String>,
    pub completed_date: Option<String>,
    pub status: String,
    pub priority: String,
    pub notes: String,
    pub created_at: String,
    pub updated_at: String,
}

pub struct ActionAddInput<'a> {
    pub goal_id: &'a str,
    pub milestone_id: Option<&'a str>,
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

pub struct ActionUpdateInput<'a> {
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

pub async fn add_action(connection: &mut SqliteConnection, input: ActionAddInput<'_>) -> Result<String, AppError> {
    ensure_goal_exists(connection, input.goal_id).await?;
    if let Some(milestone) = input.milestone_id {
        ensure_milestone_exists(connection, milestone).await?;
    }
    let due_date = date_or_default(input.due, 3)?;
    validate_due_range(due_date, 1, 3, "action due date must be within 1..=3 days")?;
    let priority = normalize_priority(input.priority)?;
    let status = input.status.unwrap_or_else(|| "BACKLOG".to_string());
    let id = new_id();
    let now = timestamp();
    sqlx::query(
        "INSERT INTO actions (id,goal_id,milestone_id,title,description,success_criteria,due_date,completed_date,target_value,target_units,status,priority,notes,created_at,updated_at)
         VALUES (?1,?2,?3,?4,?5,?6,?7,NULL,?8,?9,?10,?11,?12,?13,?13)",
    )
    .bind(&id)
    .bind(input.goal_id)
    .bind(input.milestone_id)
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

#[derive(Debug, Tabled)]
pub struct ActionListRow {
    pub id: String,
    pub goal_id: String,
    pub milestone_id: String,
    pub title: String,
    pub due_date: String,
    pub target_value: String,
    pub target_units: String,
    pub completed_date: String,
    pub status: String,
    pub priority: String,
}

impl From<Action> for ActionListRow {
    fn from(action: Action) -> Self {
        Self {
            id: action.id,
            goal_id: action.goal_id,
            milestone_id: action.milestone_id.unwrap_or_default(),
            title: action.title,
            due_date: action.due_date,
            target_value: display_optional_f64(action.target_value.as_ref()),
            target_units: display_optional_string(action.target_units.as_deref()),
            completed_date: display_optional_string(action.completed_date.as_deref()),
            status: action.status,
            priority: action.priority,
        }
    }
}

pub async fn list(connection: &mut SqliteConnection) -> Result<Vec<ActionListRow>, AppError> {
    let rows = sqlx::query_as::<_, Action>("SELECT * FROM actions ORDER BY created_at DESC")
        .fetch_all(&mut *connection)
        .await?;
    Ok(rows.into_iter().map(ActionListRow::from).collect())
}

pub async fn get_action(connection: &mut SqliteConnection, id: &str) -> Result<Action, AppError> {
    let action = sqlx::query_as::<_, Action>("SELECT * FROM actions WHERE id = ?1")
        .bind(id)
        .fetch_optional(&mut *connection)
        .await?;
    action.ok_or_else(|| AppError::InvalidInput(format!("Action with ID {id} not found")))
}

pub async fn update_action(connection: &mut SqliteConnection, input: ActionUpdateInput<'_>) -> Result<(), AppError> {
    if let Some(priority) = input.priority.as_deref()
        && priority != "LOW"
        && priority != "MEDIUM"
        && priority != "HIGH"
    {
        return Err(AppError::InvalidInput("priority must be one of LOW, MEDIUM, HIGH".to_string()));
    }

    let due_date = if let Some(due) = input.due {
        let parsed = date_or_default(Some(due), 3)?;
        validate_due_range(parsed, 1, 3, "action due date must be within 1..=3 days")?;
        Some(parsed.to_string())
    } else {
        None
    };

    sqlx::query(
        "UPDATE actions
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

pub async fn complete_action(connection: &mut SqliteConnection, id: &str) -> Result<(), AppError> {
    sqlx::query("UPDATE actions SET status='COMPLETED', completed_date=?1, updated_at=?1 WHERE id=?2")
        .bind(timestamp())
        .bind(id)
        .execute(&mut *connection)
        .await?;
    Ok(())
}

pub async fn delete_action(connection: &mut SqliteConnection, id: &str) -> Result<(), AppError> {
    sqlx::query("DELETE FROM actions WHERE id=?1").bind(id).execute(&mut *connection).await?;
    Ok(())
}
