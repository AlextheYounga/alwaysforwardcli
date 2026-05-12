use crate::error::AppError;
use crate::models::common::{new_id, timestamp};
use sqlx::{Row, SqliteConnection};
use tabled::Tabled;

#[derive(Debug, sqlx::FromRow, Tabled)]
#[expect(clippy::module_name_repetitions, reason = "type represents memory list row for CLI table output")]
pub struct MemoryEntry {
    pub key: String,
    pub content: String,
    pub tags: String,
}

pub struct Memory {
    pub id: String,
    pub key: String,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
    pub tags: Vec<String>,
}

pub async fn store(
    connection: &mut SqliteConnection,
    key: &str,
    content: &str,
    tags: &[String],
) -> Result<(), AppError> {
    let normalized_tags = normalize_tags(tags)?;
    let now = timestamp();
    let memory_id = sqlx::query_scalar::<_, String>(
        "INSERT INTO memories (id,key,content,created_at,updated_at)
         VALUES (?1,?2,?3,?4,?4)
         ON CONFLICT(key) DO UPDATE SET content=excluded.content, updated_at=excluded.updated_at
         RETURNING id",
    )
    .bind(new_id())
    .bind(key)
    .bind(content)
    .bind(now)
    .fetch_one(&mut *connection)
    .await?;

    sqlx::query("DELETE FROM memory_tags WHERE memory_id=?1").bind(&memory_id).execute(&mut *connection).await?;

    for tag in normalized_tags {
        sqlx::query("INSERT INTO memory_tags (memory_id,tag) VALUES (?1,?2)")
            .bind(&memory_id)
            .bind(tag)
            .execute(&mut *connection)
            .await?;
    }

    Ok(())
}

pub async fn recall(
    connection: &mut SqliteConnection,
    query: &str,
    tag: Option<&str>,
    limit: i64,
) -> Result<Vec<MemoryEntry>, AppError> {
    let normalized_tag = normalize_optional_tag(tag)?;
    let like = format!("%{query}%");
    let rows = sqlx::query_as::<_, MemoryEntry>(
        "SELECT m.key, m.content, COALESCE(GROUP_CONCAT(mt.tag, ','), '') AS tags
         FROM memories m
         LEFT JOIN memory_tags mt ON mt.memory_id = m.id
         WHERE (LOWER(m.key) LIKE LOWER(?1) OR LOWER(m.content) LIKE LOWER(?1))
           AND (?2 IS NULL OR EXISTS (
             SELECT 1 FROM memory_tags mt2
             WHERE mt2.memory_id = m.id AND mt2.tag = ?2
           ))
         GROUP BY m.id
         ORDER BY m.updated_at DESC
         LIMIT ?3",
    )
    .bind(like)
    .bind(normalized_tag)
    .bind(limit.max(1))
    .fetch_all(&mut *connection)
    .await?;

    Ok(rows)
}

pub async fn list(connection: &mut SqliteConnection, tag: Option<&str>) -> Result<Vec<MemoryEntry>, AppError> {
    let normalized_tag = normalize_optional_tag(tag)?;
    let rows = sqlx::query_as::<_, MemoryEntry>(
        "SELECT m.key, m.content, COALESCE(GROUP_CONCAT(mt.tag, ','), '') AS tags
         FROM memories m
         LEFT JOIN memory_tags mt ON mt.memory_id = m.id
         WHERE (?1 IS NULL OR EXISTS (
             SELECT 1 FROM memory_tags mt2
             WHERE mt2.memory_id = m.id AND mt2.tag = ?1
         ))
         GROUP BY m.id
         ORDER BY m.updated_at DESC",
    )
    .bind(normalized_tag)
    .fetch_all(&mut *connection)
    .await?;

    Ok(rows)
}

pub async fn get(connection: &mut SqliteConnection, key: &str) -> Result<Memory, AppError> {
    let row = sqlx::query(
        "SELECT m.id, m.key, m.content, m.created_at, m.updated_at,
                COALESCE(GROUP_CONCAT(mt.tag, ','), '') AS tags
         FROM memories m
         LEFT JOIN memory_tags mt ON mt.memory_id = m.id
         WHERE m.key = ?1
         GROUP BY m.id",
    )
    .bind(key)
    .fetch_optional(&mut *connection)
    .await?;

    let Some(row) = row else {
        return Err(AppError::InvalidInput(format!("Memory with key {key} not found")));
    };

    let tags_csv = row.get::<String, _>("tags");
    let tags = if tags_csv.is_empty() { Vec::new() } else { tags_csv.split(',').map(str::to_string).collect() };

    Ok(Memory {
        id: row.get("id"),
        key: row.get("key"),
        content: row.get("content"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        tags,
    })
}

pub async fn delete(connection: &mut SqliteConnection, key: &str) -> Result<(), AppError> {
    sqlx::query("DELETE FROM memories WHERE key=?1").bind(key).execute(&mut *connection).await?;
    Ok(())
}

fn normalize_tags(tags: &[String]) -> Result<Vec<String>, AppError> {
    let mut normalized = Vec::with_capacity(tags.len());
    for tag in tags {
        let parsed = normalize_tag(tag)?;
        if !normalized.contains(&parsed) {
            normalized.push(parsed);
        }
    }
    Ok(normalized)
}

fn normalize_optional_tag(tag: Option<&str>) -> Result<Option<String>, AppError> {
    tag.map(normalize_tag).transpose()
}

fn normalize_tag(tag: &str) -> Result<String, AppError> {
    let normalized = tag.trim().to_lowercase();
    let len = normalized.len();
    let valid = (1..=30).contains(&len) && normalized.chars().all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit());
    if !valid {
        return Err(AppError::InvalidInput("tag must be lowercase alphanumeric with length 1..=30".to_string()));
    }
    Ok(normalized)
}
