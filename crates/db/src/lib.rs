//! SQLite persistence for sessions and deterministic routing turns.
//!
//! This is a host adapter. The kernel and router stay pure.

use std::fmt;
use std::fs;
use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

#[derive(Debug)]
pub enum DbError {
    Sql(rusqlite::Error),
    Io(std::io::Error),
    Json(serde_json::Error),
}

impl fmt::Display for DbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DbError::Sql(error) => write!(f, "database error: {error}"),
            DbError::Io(error) => write!(f, "database io: {error}"),
            DbError::Json(error) => write!(f, "database json: {error}"),
        }
    }
}

impl std::error::Error for DbError {}

impl From<rusqlite::Error> for DbError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sql(error)
    }
}

impl From<std::io::Error> for DbError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for DbError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Turn {
    pub seq: i64,
    pub input: String,
    pub route: String,
    pub output: String,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub place: String,
    pub timezone: String,
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SessionInfo {
    pub id: String,
    pub created_at: String,
    pub turns: i64,
}

pub struct Store {
    connection: Connection,
}

impl Store {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DbError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        let connection = Connection::open(path)?;
        Self::configure(connection)
    }

    pub fn memory() -> Result<Self, DbError> {
        Self::configure(Connection::open_in_memory()?)
    }

    fn configure(connection: Connection) -> Result<Self, DbError> {
        connection.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;
             CREATE TABLE IF NOT EXISTS sessions (
                 id TEXT PRIMARY KEY,
                 created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
             ) STRICT;
             CREATE TABLE IF NOT EXISTS turns (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 session_id TEXT NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
                 seq INTEGER NOT NULL,
                 input TEXT NOT NULL,
                 route TEXT NOT NULL,
                 output TEXT NOT NULL,
                 created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
                 UNIQUE(session_id, seq)
             ) STRICT;
             CREATE INDEX IF NOT EXISTS turns_session_seq ON turns(session_id, seq);
             CREATE TABLE IF NOT EXISTS profiles (
                 session_id TEXT PRIMARY KEY REFERENCES sessions(id) ON DELETE CASCADE,
                 place TEXT NOT NULL,
                 timezone TEXT NOT NULL,
                 latitude REAL NOT NULL,
                 longitude REAL NOT NULL,
                 updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
             ) STRICT;",
        )?;
        Ok(Self { connection })
    }

    pub fn record(
        &mut self,
        session: &str,
        input: &str,
        route: &str,
        output: &str,
    ) -> Result<Turn, DbError> {
        let transaction = self.connection.transaction()?;
        transaction.execute(
            "INSERT OR IGNORE INTO sessions(id) VALUES (?1)",
            params![session],
        )?;
        let seq: i64 = transaction.query_row(
            "SELECT COALESCE(MAX(seq), 0) + 1 FROM turns WHERE session_id = ?1",
            params![session],
            |row| row.get(0),
        )?;
        transaction.execute(
            "INSERT INTO turns(session_id, seq, input, route, output)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![session, seq, input, route, output],
        )?;
        let created_at: String = transaction.query_row(
            "SELECT created_at FROM turns WHERE session_id = ?1 AND seq = ?2",
            params![session, seq],
            |row| row.get(0),
        )?;
        transaction.commit()?;
        Ok(Turn {
            seq,
            input: input.to_string(),
            route: route.to_string(),
            output: output.to_string(),
            created_at,
        })
    }

    pub fn history(&self, session: &str, limit: u32) -> Result<Vec<Turn>, DbError> {
        let mut statement = self.connection.prepare(
            "SELECT seq, input, route, output, created_at
             FROM turns WHERE session_id = ?1
             ORDER BY seq DESC LIMIT ?2",
        )?;
        let mut turns: Vec<Turn> = statement
            .query_map(params![session, limit], |row| {
                Ok(Turn {
                    seq: row.get(0)?,
                    input: row.get(1)?,
                    route: row.get(2)?,
                    output: row.get(3)?,
                    created_at: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        turns.reverse();
        Ok(turns)
    }

    pub fn save_profile(&mut self, session: &str, profile: &Profile) -> Result<(), DbError> {
        let transaction = self.connection.transaction()?;
        transaction.execute(
            "INSERT OR IGNORE INTO sessions(id) VALUES (?1)",
            params![session],
        )?;
        transaction.execute(
            "INSERT INTO profiles(session_id, place, timezone, latitude, longitude)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(session_id) DO UPDATE SET
                 place = excluded.place,
                 timezone = excluded.timezone,
                 latitude = excluded.latitude,
                 longitude = excluded.longitude,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')",
            params![
                session,
                profile.place,
                profile.timezone,
                profile.latitude,
                profile.longitude
            ],
        )?;
        transaction.commit()?;
        Ok(())
    }

    pub fn profile(&self, session: &str) -> Result<Option<Profile>, DbError> {
        let profile = self
            .connection
            .query_row(
                "SELECT place, timezone, latitude, longitude FROM profiles WHERE session_id = ?1",
                params![session],
                |row| {
                    Ok(Profile {
                        place: row.get(0)?,
                        timezone: row.get(1)?,
                        latitude: row.get(2)?,
                        longitude: row.get(3)?,
                    })
                },
            )
            .optional()?;
        Ok(profile)
    }

    pub fn ensure_session(&mut self, session: &str) -> Result<(), DbError> {
        self.connection.execute(
            "INSERT OR IGNORE INTO sessions(id) VALUES (?1)",
            params![session],
        )?;
        Ok(())
    }

    /// Create the next free `session-N` and return its id.
    pub fn new_session(&mut self) -> Result<String, DbError> {
        let mut index = self.sessions()?.len() + 1;
        loop {
            let candidate = format!("session-{index}");
            let exists: i64 = self.connection.query_row(
                "SELECT COUNT(*) FROM sessions WHERE id = ?1",
                params![candidate],
                |row| row.get(0),
            )?;
            if exists == 0 {
                self.ensure_session(&candidate)?;
                return Ok(candidate);
            }
            index += 1;
        }
    }

    pub fn last_domain(&self, session: &str) -> Result<Option<String>, DbError> {
        let route: Option<String> = self
            .connection
            .query_row(
                "SELECT route FROM turns WHERE session_id = ?1 ORDER BY seq DESC LIMIT 1",
                params![session],
                |row| row.get(0),
            )
            .ok();
        let Some(route) = route else {
            return Ok(None);
        };
        let value: serde_json::Value = serde_json::from_str(&route)?;
        Ok(value
            .get("domain")
            .and_then(|domain| domain.as_str())
            .map(str::to_string))
    }

    pub fn sessions(&self) -> Result<Vec<SessionInfo>, DbError> {
        let mut statement = self.connection.prepare(
            "SELECT s.id, s.created_at, COUNT(t.id)
             FROM sessions s LEFT JOIN turns t ON t.session_id = s.id
             GROUP BY s.id, s.created_at ORDER BY s.created_at, s.id",
        )?;
        let sessions = statement
            .query_map([], |row| {
                Ok(SessionInfo {
                    id: row.get(0)?,
                    created_at: row.get(1)?,
                    turns: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(sessions)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_are_ordered_and_persisted() {
        let mut store = Store::memory().unwrap();
        store
            .record("s1", "2+2", "{\"domain\":\"calc\"}", "4")
            .unwrap();
        store
            .record(
                "s1",
                "แยกตัวประกอบ x^2-1",
                "{\"domain\":\"calc\",\"tool\":\"calc.factor\"}",
                "(x + 1)*(x - 1)",
            )
            .unwrap();
        let history = store.history("s1", 10).unwrap();
        assert_eq!(history.len(), 2);
        assert_eq!(history[0].seq, 1);
        assert_eq!(history[1].seq, 2);
        assert_eq!(store.last_domain("s1").unwrap().as_deref(), Some("calc"));
        assert_eq!(store.sessions().unwrap()[0].turns, 2);
    }

    #[test]
    fn profile_round_trips() {
        let mut store = Store::memory().unwrap();
        let profile = Profile {
            place: "Bangkok, Thailand".to_string(),
            timezone: "Asia/Bangkok".to_string(),
            latitude: 13.75,
            longitude: 100.5,
        };
        store.save_profile("s", &profile).unwrap();
        assert_eq!(store.profile("s").unwrap(), Some(profile));
        assert_eq!(store.profile("other").unwrap(), None);
    }

    #[test]
    fn sessions_are_isolated() {
        let mut store = Store::memory().unwrap();
        store.record("a", "1+1", "{}", "2").unwrap();
        store.record("b", "2+2", "{}", "4").unwrap();
        assert_eq!(store.history("a", 10).unwrap().len(), 1);
        assert_eq!(store.history("b", 10).unwrap().len(), 1);
    }
}
