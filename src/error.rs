use std::error::Error as StdError;
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::io::Error as IoError;

#[derive(Debug)]
pub enum AppError {
    Io(IoError),
    Db(rusqlite::Error),
    Json(serde_json::Error),
    InvalidInput(&'static str),
}

impl Display for AppError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Io(err) => write!(formatter, "io error: {err}"),
            Self::Db(err) => write!(formatter, "database error: {err}"),
            Self::Json(err) => write!(formatter, "json error: {err}"),
            Self::InvalidInput(message) => write!(formatter, "invalid input: {message}"),
        }
    }
}

impl StdError for AppError {}

impl From<IoError> for AppError {
    fn from(value: IoError) -> Self {
        Self::Io(value)
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Db(value)
    }
}

impl From<serde_json::Error> for AppError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}
