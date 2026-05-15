use crate::error::AppError;
use crate::models::common::{
    date_or_default, display_optional_f64, display_optional_string, new_id, normalize_priority, timestamp,
    validate_due_range,
};
use sqlx::SqliteConnection;
use tabled::Tabled;

#[derive(Debug, sqlx::FromRow)]
pub struct Burn {
    pub id: String,
    pub title: String,
    pub description: String,
    pub success_criteria: Option<String>,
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

pub struct BurnUpdateInput<'a> {
    pub id: &'a str,
    pub title: Option<String>,
    pub description: Option<String>,
    pub success_criteria: Option<String>,
    pub due: Option<String>,
    pub priority: Option<String>,
    pub target_value: Option<f64>,
    pub target_units: Option<String>,
    pub status: Option<String>,
    pub notes: Option<String>,
}

pub struct BurnAddInput<'a> {
    pub title: &'a str,
    pub description: Option<String>,
    pub success_criteria: Option<String>,
    pub due: Option<String>,
    pub target_value: Option<f64>,
    pub target_units: Option<String>,
    pub status: Option<String>,
    pub notes: Option<String>,
    pub priority: Option<String>,
}

pub async fn add_burn(connection: &mut SqliteConnection, input: BurnAddInput<'_>) -> Result<String, AppError> {
    let due_date = date_or_default(input.due, 1)?;
    validate_due_range(due_date, 0, 3, "burn due date must be within 0..=3 days")?;
    let priority = normalize_priority(input.priority)?;
    let status = input.status.unwrap_or_else(|| "BACKLOG".to_string());
    let id = new_id();
    let now = timestamp();
    sqlx::query(
        "INSERT INTO burns (id,title,description,success_criteria,due_date,completed_date,target_value,target_units,status,priority,notes,created_at,updated_at)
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
    .bind(priority)
    .bind(input.notes.unwrap_or_default())
    .bind(now)
    .execute(&mut *connection)
    .await?;
    Ok(id)
}

#[derive(Debug, Tabled)]
pub struct BurnListRow {
    pub id: String,
    pub title: String,
    pub due_date: String,
    pub target_value: String,
    pub target_units: String,
    pub completed_date: String,
    pub status: String,
    pub priority: String,
}

impl From<Burn> for BurnListRow {
    fn from(burn: Burn) -> Self {
        Self {
            id: burn.id,
            title: burn.title,
            due_date: burn.due_date,
            target_value: display_optional_f64(burn.target_value.as_ref()),
            target_units: display_optional_string(burn.target_units.as_deref()),
            completed_date: display_optional_string(burn.completed_date.as_deref()),
            status: burn.status,
            priority: burn.priority,
        }
    }
}

pub async fn list(connection: &mut SqliteConnection) -> Result<Vec<BurnListRow>, AppError> {
    let rows =
        sqlx::query_as::<_, Burn>("SELECT * FROM burns ORDER BY created_at DESC").fetch_all(&mut *connection).await?;
    Ok(rows.into_iter().map(BurnListRow::from).collect())
}

pub async fn get_burn(connection: &mut SqliteConnection, id: &str) -> Result<Burn, AppError> {
    let burn = sqlx::query_as::<_, Burn>("SELECT * FROM burns WHERE id = ?1")
        .bind(id)
        .fetch_optional(&mut *connection)
        .await?;
    burn.ok_or_else(|| AppError::InvalidInput(format!("Burn item with ID {id} not found")))
}

pub async fn update_burn(connection: &mut SqliteConnection, input: BurnUpdateInput<'_>) -> Result<(), AppError> {
    if let Some(priority) = input.priority.as_deref()
        && priority != "LOW"
        && priority != "MEDIUM"
        && priority != "HIGH"
    {
        return Err(AppError::InvalidInput("priority must be one of LOW, MEDIUM, HIGH".to_string()));
    }

    let due_date = if let Some(due) = input.due {
        let parsed = date_or_default(Some(due), 1)?;
        validate_due_range(parsed, 0, 3, "burn due date must be within 0..=3 days")?;
        Some(parsed.to_string())
    } else {
        None
    };

    sqlx::query(
        "UPDATE burns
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

pub async fn complete_burn(connection: &mut SqliteConnection, id: &str) -> Result<(), AppError> {
    sqlx::query("UPDATE burns SET status='COMPLETED', completed_date=?1, updated_at=?1 WHERE id=?2")
        .bind(timestamp())
        .bind(id)
        .execute(&mut *connection)
        .await?;
    Ok(())
}

pub async fn delete_burn(connection: &mut SqliteConnection, id: &str) -> Result<(), AppError> {
    sqlx::query("DELETE FROM burns WHERE id=?1").bind(id).execute(&mut *connection).await?;
    Ok(())
}
