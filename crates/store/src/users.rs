use airquiz_core::Millis;
use airquiz_core::protocol::{AppSettings, User, UserRole};
use rusqlite::{OptionalExtension, Row, params};

use crate::db::{from_json, from_word, to_json, to_word};
use crate::{Db, Result, UserRecord};

const COLUMNS: &str = "id, username, display_name, role, disabled, password_hash, created_at";

fn read_user(row: &Row) -> rusqlite::Result<(User, String, String)> {
    let user = User {
        id: row.get(0)?,
        username: row.get(1)?,
        display_name: row.get(2)?,
        role: UserRole::Teacher,
        disabled: row.get(4)?,
        created_at: row.get(6)?,
    };
    Ok((user, row.get(3)?, row.get(5)?))
}

fn record((mut user, role, password_hash): (User, String, String)) -> Result<UserRecord> {
    user.role = from_word(&role)?;
    Ok(UserRecord { user, password_hash })
}

impl Db<'_> {
    pub fn insert_user(&self, user: &User, password_hash: &str) -> Result<()> {
        self.conn.execute(
            &format!("INSERT INTO users ({COLUMNS}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)"),
            params![
                user.id,
                user.username,
                user.display_name,
                to_word(&user.role)?,
                user.disabled,
                password_hash,
                user.created_at
            ],
        )?;
        Ok(())
    }

    pub fn update_user(&self, user: &User, password_hash: &str) -> Result<()> {
        Self::expect_change(self.conn.execute(
            "UPDATE users SET display_name = ?2, role = ?3, disabled = ?4, password_hash = ?5 WHERE id = ?1",
            params![user.id, user.display_name, to_word(&user.role)?, user.disabled, password_hash],
        )?)
    }

    pub fn delete_user(&self, id: &str) -> Result<()> {
        Self::expect_change(self.conn.execute("DELETE FROM users WHERE id = ?1", [id])?)
    }

    pub fn user(&self, id: &str) -> Result<Option<UserRecord>> {
        let found = self
            .conn
            .query_row(&format!("SELECT {COLUMNS} FROM users WHERE id = ?1"), [id], read_user)
            .optional()?;
        found.map(record).transpose()
    }

    pub fn user_by_name(&self, username: &str) -> Result<Option<UserRecord>> {
        let found = self
            .conn
            .query_row(&format!("SELECT {COLUMNS} FROM users WHERE username = ?1"), [username], read_user)
            .optional()?;
        found.map(record).transpose()
    }

    pub fn users(&self) -> Result<Vec<User>> {
        let mut statement =
            self.conn.prepare(&format!("SELECT {COLUMNS} FROM users ORDER BY created_at, username"))?;
        let rows = statement.query_map([], read_user)?;
        rows.map(|row| Ok(record(row?)?.user)).collect()
    }

    /// Accounts that could still administer the server if `except` could not.
    pub fn other_admins(&self, except: &str) -> Result<u32> {
        Ok(self.conn.query_row(
            "SELECT count(*) FROM users WHERE role = 'admin' AND disabled = 0 AND id <> ?1",
            [except],
            |row| row.get(0),
        )?)
    }

    pub fn has_users(&self) -> Result<bool> {
        Ok(self.conn.query_row("SELECT EXISTS (SELECT 1 FROM users)", [], |row| row.get(0))?)
    }

    pub fn insert_login(&self, token_hash: &[u8; 32], user_id: &str, expires_at: Millis) -> Result<()> {
        self.conn.execute(
            "INSERT INTO logins (token_hash, user_id, expires_at) VALUES (?1, ?2, ?3)",
            params![token_hash, user_id, expires_at],
        )?;
        Ok(())
    }

    /// The signed-in user, unless the login expired or the account is disabled.
    pub fn login_user(&self, token_hash: &[u8; 32], now: Millis) -> Result<Option<User>> {
        let id: Option<String> = self
            .conn
            .query_row(
                "SELECT user_id FROM logins WHERE token_hash = ?1 AND expires_at > ?2",
                params![token_hash, now],
                |row| row.get(0),
            )
            .optional()?;
        let Some(id) = id else { return Ok(None) };
        Ok(self.user(&id)?.map(|record| record.user).filter(|user| !user.disabled))
    }

    pub fn delete_login(&self, token_hash: &[u8; 32]) -> Result<()> {
        self.conn.execute("DELETE FROM logins WHERE token_hash = ?1", [token_hash])?;
        Ok(())
    }

    /// Signs a user out everywhere, optionally keeping the current device.
    pub fn delete_logins(&self, user_id: &str, keep: Option<&[u8; 32]>) -> Result<()> {
        self.conn.execute(
            "DELETE FROM logins WHERE user_id = ?1 AND (?2 IS NULL OR token_hash <> ?2)",
            params![user_id, keep],
        )?;
        Ok(())
    }

    pub fn delete_expired_logins(&self, now: Millis) -> Result<()> {
        self.conn.execute("DELETE FROM logins WHERE expires_at <= ?1", [now])?;
        Ok(())
    }

    pub fn settings(&self, owner_id: &str) -> Result<AppSettings> {
        let body: Option<String> = self
            .conn
            .query_row("SELECT body FROM settings WHERE owner_id = ?1", [owner_id], |row| row.get(0))
            .optional()?;
        match body {
            Some(body) => from_json(&body),
            None => Ok(AppSettings::default()),
        }
    }

    pub fn save_settings(&self, owner_id: &str, settings: &AppSettings) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings (owner_id, body) VALUES (?1, ?2)
             ON CONFLICT (owner_id) DO UPDATE SET body = excluded.body",
            params![owner_id, to_json(settings)?],
        )?;
        Ok(())
    }

    pub fn meta(&self, key: &str) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row("SELECT value FROM meta WHERE key = ?1", [key], |row| row.get(0))
            .optional()?)
    }

    pub fn set_meta(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO meta (key, value) VALUES (?1, ?2)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            [key, value],
        )?;
        Ok(())
    }

    /// Hands everything to one owner: a restored hosted backup stays visible on
    /// a teacher's own computer, which has a single account.
    pub fn give_everything_to(&self, owner_id: &str) -> Result<()> {
        for table in ["quizzes", "sessions"] {
            self.conn.execute(&format!("UPDATE {table} SET owner_id = ?1"), [owner_id])?;
        }
        self.conn.execute("UPDATE OR IGNORE media SET owner_id = ?1", [owner_id])?;
        Ok(())
    }
}
