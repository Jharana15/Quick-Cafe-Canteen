//! Optional direct SQLite verification helpers.
//! Enabled with `--features db-checks` and `TEST_DB_PATH=/path/to/isolated_quick_cafe.db`.

use anyhow::{Context, Result};
use rusqlite::{Connection, OpenFlags};

pub struct TestDb {
    conn: Connection,
}

impl TestDb {
    /// Opens the isolated SQLite test database in read-only mode so assertions cannot mutate app state.
    pub fn open_readonly(path: &str) -> Result<Self> {
        let conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .with_context(|| format!("failed to open SQLite DB at {path}"))?;
        Ok(Self { conn })
    }

    pub fn count_table(&self, table_sql: &str) -> Result<i64> {
        let count: i64 = self
            .conn
            .query_row(&format!("SELECT COUNT(*) FROM {table_sql}"), [], |row| {
                row.get(0)
            })?;
        Ok(count)
    }

    pub fn payment_request_status(&self, reference: &str) -> Result<Option<(String, Option<String>)>> {
        let mut stmt = self.conn.prepare(
            "SELECT status, token_number FROM payment_request WHERE LOWER(reference) = LOWER(?1)",
        )?;
        let mut rows = stmt.query([reference])?;
        if let Some(row) = rows.next()? {
            Ok(Some((row.get(0)?, row.get(1)?)))
        } else {
            Ok(None)
        }
    }

    pub fn token_kitchen_status(&self, token_number: &str) -> Result<Vec<(String, bool)>> {
        let mut stmt = self.conn.prepare(
            "SELECT kitchen_status, is_available FROM digital_token WHERE token_number = ?1 AND is_deleted = 0",
        )?;
        let rows = stmt.query_map([token_number], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?))
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn user_is_deleted(&self, email: &str) -> Result<Option<bool>> {
        let mut stmt = self
            .conn
            .prepare("SELECT is_deleted FROM user WHERE LOWER(email) = LOWER(?1)")?;
        let mut rows = stmt.query([email])?;
        if let Some(row) = rows.next()? {
            Ok(Some(row.get(0)?))
        } else {
            Ok(None)
        }
    }
}
