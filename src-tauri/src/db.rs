use std::{collections::HashMap, path::Path, sync::Mutex};

use chrono::{Local, NaiveDate, TimeZone, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

use crate::classifier::Category;

#[derive(Debug, Clone, Serialize)]
pub struct Session {
    pub id: i64,
    pub app_name: String,
    pub category: String,
    pub started_at: i64,
    pub ended_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DaySummary {
    pub date: String,
    pub total_ms: i64,
    pub by_category: HashMap<String, i64>,
}

pub struct Database {
    connection: Mutex<Connection>,
}

pub fn init(path: &Path) -> Result<Database, String> {
    let connection = Connection::open(path).map_err(|error| error.to_string())?;
    Ok(Database {
        connection: Mutex::new(connection),
    })
}

#[allow(dead_code)]
pub fn init_memory() -> Result<Database, String> {
    let connection = Connection::open_in_memory().map_err(|error| error.to_string())?;
    Ok(Database {
        connection: Mutex::new(connection),
    })
}

impl Database {
    pub fn migrate(&self) -> Result<(), String> {
        let connection = self.lock()?;
        connection
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS sessions (
                  id          INTEGER PRIMARY KEY AUTOINCREMENT,
                  app_name    TEXT    NOT NULL,
                  category    TEXT    NOT NULL,
                  started_at  INTEGER NOT NULL,
                  ended_at    INTEGER,
                  duration_ms INTEGER GENERATED ALWAYS AS (
                    CASE WHEN ended_at IS NOT NULL THEN ended_at - started_at ELSE NULL END
                  ) VIRTUAL
                );

                CREATE INDEX IF NOT EXISTS idx_sessions_started_at ON sessions(started_at);
                CREATE INDEX IF NOT EXISTS idx_sessions_category   ON sessions(category);",
            )
            .map_err(|error| error.to_string())
    }

    pub fn current_session(&self) -> Result<Option<Session>, String> {
        let connection = self.lock()?;
        connection
            .query_row(
                "SELECT id, app_name, category, started_at, ended_at
                 FROM sessions
                 WHERE ended_at IS NULL
                 ORDER BY started_at DESC
                 LIMIT 1",
                [],
                row_to_session,
            )
            .optional()
            .map_err(|error| error.to_string())
    }

    pub fn sessions(&self, from: i64, to: i64) -> Result<Vec<Session>, String> {
        let connection = self.lock()?;
        let mut statement = connection
            .prepare(
                "SELECT id, app_name, category, started_at, ended_at
                 FROM sessions
                 WHERE started_at <= ?2 AND COALESCE(ended_at, ?2) >= ?1
                 ORDER BY started_at DESC",
            )
            .map_err(|error| error.to_string())?;
        let rows = statement
            .query_map(params![from, to], row_to_session)
            .map_err(|error| error.to_string())?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())
    }

    pub fn daily_summary(&self, date: &str) -> Result<DaySummary, String> {
        let day = NaiveDate::parse_from_str(date, "%Y-%m-%d").map_err(|error| error.to_string())?;
        let next_day = day.succ_opt().ok_or("invalid next date")?;
        let start = local_midnight_ms(day)?;
        let end = local_midnight_ms(next_day)?;
        let now = Utc::now().timestamp_millis();
        let sessions = self.sessions(start, end - 1)?;
        let mut by_category = empty_category_map();

        for session in sessions {
            let ended_at = session.ended_at.unwrap_or(now).min(end);
            let started_at = session.started_at.max(start);
            let duration = (ended_at - started_at).max(0);
            *by_category.entry(session.category).or_insert(0) += duration;
        }

        let total_ms = by_category.values().sum();
        Ok(DaySummary {
            date: date.to_string(),
            total_ms,
            by_category,
        })
    }

    pub fn open_session(
        &self,
        app_name: &str,
        category: &Category,
        started_at: i64,
    ) -> Result<(), String> {
        let connection = self.lock()?;
        connection
            .execute(
                "INSERT INTO sessions (app_name, category, started_at, ended_at) VALUES (?1, ?2, ?3, NULL)",
                params![app_name, category.as_str(), started_at],
            )
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    pub fn extend_current_session(&self, _ended_at: i64) -> Result<(), String> {
        Ok(())
    }

    pub fn close_current_session(&self, ended_at: i64) -> Result<(), String> {
        let connection = self.lock()?;
        let current = connection
            .query_row(
                "SELECT id, app_name, category, started_at, ended_at
                 FROM sessions
                 WHERE ended_at IS NULL
                 ORDER BY started_at DESC
                 LIMIT 1",
                [],
                row_to_session,
            )
            .optional()
            .map_err(|error| error.to_string())?;

        if let Some(session) = current {
            if ended_at - session.started_at < 10_000 {
                connection
                    .execute("DELETE FROM sessions WHERE id = ?1", params![session.id])
                    .map_err(|error| error.to_string())?;
            } else {
                connection
                    .execute(
                        "UPDATE sessions SET ended_at = ?1 WHERE id = ?2",
                        params![ended_at, session.id],
                    )
                    .map_err(|error| error.to_string())?;
            }
        }

        Ok(())
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>, String> {
        self.connection.lock().map_err(|error| error.to_string())
    }
}

fn local_midnight_ms(day: NaiveDate) -> Result<i64, String> {
    let midnight = day.and_hms_opt(0, 0, 0).ok_or("invalid start time")?;
    Ok(Local
        .from_local_datetime(&midnight)
        .single()
        .ok_or("invalid local date")?
        .timestamp_millis())
}

fn row_to_session(row: &rusqlite::Row<'_>) -> rusqlite::Result<Session> {
    Ok(Session {
        id: row.get(0)?,
        app_name: row.get(1)?,
        category: row.get(2)?,
        started_at: row.get(3)?,
        ended_at: row.get(4)?,
    })
}

fn empty_category_map() -> HashMap<String, i64> {
    ["code", "web", "communication", "inactive", "other"]
        .into_iter()
        .map(|category| (category.to_string(), 0))
        .collect()
}
