use crate::error::AppError;
use crate::models::common::{new_id, timestamp};
use chrono::{Local, NaiveDate, NaiveTime, Timelike};
use sqlx::SqliteConnection;
use std::fmt::Write;
use tabled::Tabled;

const ENTITY_TYPES: [&str; 5] = ["GOAL", "MILESTONE", "ACTION", "BURN", "IDEA"];

#[derive(Debug, sqlx::FromRow)]
pub struct Timeblock {
    pub title: String,
    pub date: String,
    pub start_time: String,
    pub end_time: String,
    pub entity_type: String,
    pub entity_id: String,
    pub is_billable: bool,
    pub billable_rate: Option<f64>,
}

#[derive(Debug, sqlx::FromRow, Tabled)]
pub struct TimeblockListRow {
    pub id: String,
    pub title: String,
    pub date: String,
    pub start_time: String,
    pub end_time: String,
    pub entity_type: String,
    pub entity_id: String,
    pub is_billable: bool,
    pub billable_rate: String,
}

#[derive(Debug, sqlx::FromRow)]
struct TimeblockListRowRaw {
    id: String,
    title: String,
    date: String,
    start_time: String,
    end_time: String,
    entity_type: String,
    entity_id: String,
    is_billable: bool,
    billable_rate: Option<f64>,
}

pub struct TimeblockAddInput<'a> {
    pub title: &'a str,
    pub date: &'a str,
    pub start_time: &'a str,
    pub end_time: &'a str,
    pub entity_type: &'a str,
    pub entity_id: &'a str,
    pub description: Option<String>,
    pub notes: Option<String>,
    pub is_billable: bool,
    pub billable_rate: Option<f64>,
}

pub struct TimeblockUpdateInput<'a> {
    pub id: &'a str,
    pub title: Option<String>,
    pub date: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub entity_type: Option<String>,
    pub entity_id: Option<String>,
    pub description: Option<String>,
    pub notes: Option<String>,
    pub is_billable: Option<bool>,
    pub billable_rate: Option<f64>,
}

pub async fn add_timeblock(
    connection: &mut SqliteConnection,
    input: TimeblockAddInput<'_>,
) -> Result<String, AppError> {
    validate_date(input.date)?;
    validate_time_range(input.start_time, input.end_time)?;
    validate_entity_type(input.entity_type)?;
    validate_billable_fields(input.is_billable, input.billable_rate)?;

    let id = new_id();
    let now = timestamp();
    sqlx::query(
        "INSERT INTO timeblocks (id,title,date,start_time,end_time,entity_type,entity_id,description,notes,is_billable,billable_rate,created_at,updated_at)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?12)",
    )
    .bind(&id)
    .bind(input.title)
    .bind(input.date)
    .bind(input.start_time)
    .bind(input.end_time)
    .bind(input.entity_type)
    .bind(input.entity_id)
    .bind(input.description.unwrap_or_default())
    .bind(input.notes.unwrap_or_default())
    .bind(input.is_billable)
    .bind(input.billable_rate)
    .bind(now)
    .execute(&mut *connection)
    .await?;
    Ok(id)
}

pub async fn update_timeblock(
    connection: &mut SqliteConnection,
    input: TimeblockUpdateInput<'_>,
) -> Result<(), AppError> {
    let existing = get_timeblock(connection, input.id).await?;
    let date = input.date.unwrap_or(existing.date);
    let start_time = input.start_time.unwrap_or(existing.start_time);
    let end_time = input.end_time.unwrap_or(existing.end_time);
    let entity_type = input.entity_type.unwrap_or(existing.entity_type);
    let entity_id = input.entity_id.unwrap_or(existing.entity_id);
    let is_billable = input.is_billable.unwrap_or(existing.is_billable);
    let billable_rate = input.billable_rate.or(existing.billable_rate);

    validate_date(&date)?;
    validate_time_range(&start_time, &end_time)?;
    validate_entity_type(&entity_type)?;
    validate_billable_fields(is_billable, billable_rate)?;

    sqlx::query(
        "UPDATE timeblocks
         SET title=COALESCE(?1,title),
             date=?2,
             start_time=?3,
             end_time=?4,
             entity_type=?5,
             entity_id=?6,
             description=COALESCE(?7,description),
             notes=COALESCE(?8,notes),
             is_billable=?9,
             billable_rate=?10,
             updated_at=?11
         WHERE id=?12",
    )
    .bind(input.title)
    .bind(date)
    .bind(start_time)
    .bind(end_time)
    .bind(entity_type)
    .bind(entity_id)
    .bind(input.description)
    .bind(input.notes)
    .bind(is_billable)
    .bind(billable_rate)
    .bind(timestamp())
    .bind(input.id)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

pub async fn delete_timeblock(connection: &mut SqliteConnection, id: &str) -> Result<(), AppError> {
    sqlx::query("DELETE FROM timeblocks WHERE id=?1").bind(id).execute(&mut *connection).await?;
    Ok(())
}

pub async fn list_by_date(connection: &mut SqliteConnection, date: NaiveDate) -> Result<Vec<Timeblock>, AppError> {
    let rows = sqlx::query_as::<_, Timeblock>(
        "SELECT title,date,start_time,end_time,entity_type,entity_id,is_billable,billable_rate
         FROM timeblocks
         WHERE date=?1
         ORDER BY start_time ASC, created_at ASC",
    )
    .bind(date.format("%Y-%m-%d").to_string())
    .fetch_all(&mut *connection)
    .await?;
    Ok(rows)
}

pub async fn list_rows_by_date(
    connection: &mut SqliteConnection,
    date: NaiveDate,
) -> Result<Vec<TimeblockListRow>, AppError> {
    let rows = sqlx::query_as::<_, TimeblockListRowRaw>(
        "SELECT id,title,date,start_time,end_time,entity_type,entity_id,is_billable,billable_rate
         FROM timeblocks
         WHERE date=?1
         ORDER BY start_time ASC, created_at ASC",
    )
    .bind(date.format("%Y-%m-%d").to_string())
    .fetch_all(&mut *connection)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| TimeblockListRow {
            id: row.id,
            title: row.title,
            date: row.date,
            start_time: row.start_time,
            end_time: row.end_time,
            entity_type: row.entity_type,
            entity_id: row.entity_id,
            is_billable: row.is_billable,
            billable_rate: row.billable_rate.map_or_else(String::new, |value| value.to_string()),
        })
        .collect())
}

pub fn render_day_schedule(date: NaiveDate, blocks: &[Timeblock], now: NaiveTime) -> String {
    let mut lines = Vec::new();
    lines.push(format!("Timeblocks: {}", date.format("%Y-%m-%d (%a)")));
    lines.push("────────────────────────────────────────────────────────────────────────".to_string());
    lines.push(String::new());

    let mut now_inserted = false;
    for hour in 0..24 {
        for minute in [0, 30] {
            let tick = NaiveTime::from_hms_opt(hour, minute, 0).unwrap_or_else(|| unreachable!());
            if !now_inserted && now >= tick && now < tick + chrono::Duration::minutes(30) {
                lines.push(format!("{} ─────────────── NOW ─────────────────────────────", now.format("%H:%M")));
                now_inserted = true;
            }

            let matching = blocks.iter().find(|block| block.start_time == tick.format("%H:%M").to_string());
            if let Some(block) = matching {
                lines.push(format_tick_with_block(tick, block));
            } else {
                lines.push(format!("{} │", tick.format("%H:%M")));
            }
        }
    }

    if !now_inserted {
        lines.push(format!("{} ─────────────── NOW ─────────────────────────────", now.format("%H:%M")));
    }

    lines.join("\n")
}

pub fn today_date() -> NaiveDate {
    Local::now().date_naive()
}

pub fn current_time() -> NaiveTime {
    let now = Local::now().time();
    NaiveTime::from_hms_opt(now.hour(), now.minute(), 0).unwrap_or_else(|| unreachable!())
}

pub fn parse_date(value: &str) -> Result<NaiveDate, AppError> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| AppError::InvalidInput("date must be YYYY-MM-DD".to_string()))
}

fn format_tick_with_block(tick: NaiveTime, block: &Timeblock) -> String {
    let mut line = format!(
        "{} ├─ {}-{}  {} ({})",
        tick.format("%H:%M"),
        block.start_time,
        block.end_time,
        block.title,
        format_args!("{} {}", block.entity_type, short_id(&block.entity_id))
    );
    if block.is_billable {
        if let Some(rate) = block.billable_rate {
            let _ = write!(line, " ${rate}/hr");
        } else {
            line.push_str(" BILLABLE");
        }
    }
    line
}

fn short_id(value: &str) -> &str {
    if value.len() <= 6 { value } else { &value[..6] }
}

fn validate_entity_type(value: &str) -> Result<(), AppError> {
    if ENTITY_TYPES.contains(&value) {
        return Ok(());
    }
    Err(AppError::InvalidInput("entity_type must be one of GOAL, MILESTONE, ACTION, BURN, IDEA".to_string()))
}

fn validate_date(value: &str) -> Result<(), AppError> {
    parse_date(value).map(|_| ())
}

fn validate_time_range(start_time: &str, end_time: &str) -> Result<(), AppError> {
    let start = NaiveTime::parse_from_str(start_time, "%H:%M")
        .map_err(|_| AppError::InvalidInput("start_time must be HH:MM".to_string()))?;
    let end = NaiveTime::parse_from_str(end_time, "%H:%M")
        .map_err(|_| AppError::InvalidInput("end_time must be HH:MM".to_string()))?;

    if end <= start {
        return Err(AppError::InvalidInput("end_time must be after start_time".to_string()));
    }
    Ok(())
}

fn validate_billable_fields(is_billable: bool, billable_rate: Option<f64>) -> Result<(), AppError> {
    if !is_billable && billable_rate.is_some() {
        return Err(AppError::InvalidInput("billable_rate requires is_billable=true".to_string()));
    }
    if let Some(rate) = billable_rate
        && rate < 0.0
    {
        return Err(AppError::InvalidInput("billable_rate must be >= 0".to_string()));
    }
    Ok(())
}

async fn get_timeblock(connection: &mut SqliteConnection, id: &str) -> Result<Timeblock, AppError> {
    let row = sqlx::query_as::<_, Timeblock>(
        "SELECT title,date,start_time,end_time,entity_type,entity_id,is_billable,billable_rate
         FROM timeblocks
         WHERE id=?1",
    )
    .bind(id)
    .fetch_optional(&mut *connection)
    .await?;
    row.ok_or_else(|| AppError::InvalidInput(format!("Timeblock with ID {id} not found")))
}
