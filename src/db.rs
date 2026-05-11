use crate::config::AppPaths;
use crate::error::AppError;
use sqlx::{Connection, SqliteConnection, sqlite::SqliteConnectOptions};
use std::str::FromStr;

pub async fn open_connection(paths: &AppPaths) -> Result<SqliteConnection, AppError> {
    let db_url = format!("sqlite:{}", paths.db_path.display());
    let options = SqliteConnectOptions::from_str(&db_url)?.create_if_missing(true);
    let connection = SqliteConnection::connect_with(&options).await?;
    Ok(connection)
}
