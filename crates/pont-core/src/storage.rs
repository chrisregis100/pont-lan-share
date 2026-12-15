//! Historique et réglages dans une base SQLite locale.
//! Rien n'est envoyé hors de la machine : le fichier `pont.db` reste dans le dossier de données.

use std::path::Path;
use std::sync::Mutex;

use rusqlite::{params, Connection};

use crate::error::Result;
use crate::models::{HistoryEntry, Settings};
use crate::util::{now_secs, random_id};

pub struct Store {
    conn: Mutex<Connection>,
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS meta (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS history (
                id TEXT PRIMARY KEY,
                direction TEXT NOT NULL,
                peer_alias TEXT NOT NULL,
                peer_fingerprint TEXT NOT NULL,
                file_name TEXT NOT NULL,
                size INTEGER NOT NULL,
                status TEXT NOT NULL,
                kind TEXT NOT NULL,
                created_at INTEGER NOT NULL
            );
            ",
        )?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn connection(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|error| error.into_inner())
    }

    pub fn load_settings(&self) -> Result<Option<Settings>> {
        let conn = self.connection();
        let mut statement = conn.prepare("SELECT value FROM meta WHERE key = 'settings'")?;
        let mut rows = statement.query([])?;
        let Some(row) = rows.next()? else {
            return Ok(None);
        };
        let value: String = row.get(0)?;
        Ok(Some(serde_json::from_str(&value)?))
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<()> {
        let value = serde_json::to_string(settings)?;
        let conn = self.connection();
        conn.execute(
            "INSERT INTO meta (key, value) VALUES ('settings', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![value],
        )?;
        Ok(())
    }

    pub fn insert_history(
        &self,
        direction: &str,
        peer_alias: &str,
        peer_fingerprint: &str,
        file_name: &str,
        size: u64,
        status: &str,
        kind: &str,
    ) -> Result<()> {
        let conn = self.connection();
        conn.execute(
            "INSERT INTO history (
                id, direction, peer_alias, peer_fingerprint, file_name, size, status, kind, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                random_id(),
                direction,
                peer_alias,
                peer_fingerprint,
                file_name,
                size as i64,
                status,
                kind,
                now_secs(),
            ],
        )?;
        Ok(())
    }

    pub fn list_history(&self) -> Result<Vec<HistoryEntry>> {
        let conn = self.connection();
        let mut statement = conn.prepare(
            "SELECT id, direction, peer_alias, peer_fingerprint, file_name, size, status, kind, created_at
             FROM history
             ORDER BY created_at DESC, rowid DESC
             LIMIT 500",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(HistoryEntry {
                id: row.get(0)?,
                direction: row.get(1)?,
                peer_alias: row.get(2)?,
                peer_fingerprint: row.get(3)?,
                file_name: row.get(4)?,
                size: row.get::<_, i64>(5)? as u64,
                status: row.get(6)?,
                kind: row.get(7)?,
                created_at: row.get(8)?,
            })
        })?;
        let mut entries = Vec::new();
        for row in rows {
            entries.push(row?);
        }
        Ok(entries)
    }
}
