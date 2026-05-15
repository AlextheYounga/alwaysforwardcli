use crate::error::AppError;
use chrono::{Duration, NaiveDate, Utc};
use std::string::ToString;

pub fn today() -> NaiveDate {
    Utc::now().date_naive()
}

pub fn date_or_default(date: Option<String>, default_days: i64) -> Result<NaiveDate, AppError> {
    if let Some(value) = date {
        NaiveDate::parse_from_str(&value, "%Y-%m-%d")
            .map_err(|_| AppError::InvalidInput("date must be YYYY-MM-DD".to_string()))
    } else {
        Ok(today() + Duration::days(default_days))
    }
}

pub fn validate_due_range(
    due_date: NaiveDate,
    min_days: i64,
    max_days: i64,
    label: &'static str,
) -> Result<(), AppError> {
    let delta = (due_date - today()).num_days();
    if delta < min_days || delta > max_days {
        return Err(AppError::InvalidInput(label.to_string()));
    }
    Ok(())
}

pub fn timestamp() -> String {
    Utc::now().to_rfc3339()
}

pub fn new_id() -> String {
    ulid::Ulid::new().to_string()
}

pub fn normalize_priority(priority: Option<String>) -> Result<String, AppError> {
    let value = priority.unwrap_or_else(|| "MEDIUM".to_string());
    match value.as_str() {
        "LOW" | "MEDIUM" | "HIGH" => Ok(value),
        _ => Err(AppError::InvalidInput("priority must be one of LOW, MEDIUM, HIGH".to_string())),
    }
}

pub fn display_optional_string(value: Option<&str>) -> String {
    value.unwrap_or_default().to_string()
}

pub fn display_optional_f64(value: Option<&f64>) -> String {
    value.map(ToString::to_string).unwrap_or_default()
}
