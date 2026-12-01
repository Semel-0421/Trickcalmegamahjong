//! SQLite storage: users (hashed account keys), stats and sessions.

use hmac::{Hmac, KeyInit, Mac};
use rusqlite::{Connection, params};
use sha2::Sha256;
use std::{
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

const MIGRATIONS: &[&str] = &[include_str!("migrations/0001_init.sql")];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub id: i64,
    pub nickname: Option<String>,
    pub games: i64,
    pub firsts: i64,
    pub rank_sum: i64,
}

fn optional<T>(r: rusqlite::Result<T>) -> rusqlite::Result<Option<T>> {
    match r {
        Ok(v) => Ok(Some(v)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e),
    }
}

pub struct Db {
    conn: Connection,
}

/// hex(HMAC-SHA256(hmac_key, "<provider>:<provider_user_id>")). The raw
/// provider id is never stored.
pub fn account_key(provider: &str, provider_user_id: &str, hmac_key: &[u8]) -> String {
    let mut mac =
        <Hmac<Sha256> as KeyInit>::new_from_slice(hmac_key).expect("hmac accepts any key length");
    mac.update(format!("{provider}:{provider_user_id}").as_bytes());
    let bytes = mac.finalize().into_bytes();
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

impl Db {
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        Self::init(Connection::open(path)?)
    }

    fn init(conn: Connection) -> rusqlite::Result<Self> {
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", true)?;
        let mut db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&mut self) -> rusqlite::Result<()> {
        let applied: i64 = self
            .conn
            .pragma_query_value(None, "user_version", |r| r.get(0))?;
        for (i, sql) in MIGRATIONS.iter().enumerate().skip(applied as usize) {
            let tx = self.conn.transaction()?;
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", i as i64 + 1)?;
            tx.commit()?;
        }
        Ok(())
    }

    pub fn schema_version(&self) -> rusqlite::Result<i64> {
        self.conn
            .pragma_query_value(None, "user_version", |r| r.get(0))
    }

    pub fn find_or_create_user(
        &mut self,
        provider: &str,
        provider_user_id: &str,
        hmac_key: &[u8],
    ) -> rusqlite::Result<i64> {
        let key = account_key(provider, provider_user_id, hmac_key);
        let tx = self.conn.transaction()?;
        let existing: Option<i64> = tx
            .query_row("SELECT id FROM users WHERE account_key = ?1", [&key], |r| {
                r.get(0)
            })
            .map(Some)
            .or_else(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => Ok(None),
                e => Err(e),
            })?;
        let id = match existing {
            Some(id) => id,
            None => {
                tx.execute(
                    "INSERT INTO users (provider, account_key, created_at) VALUES (?1, ?2, ?3)",
                    params![provider, key, now()],
                )?;
                let id = tx.last_insert_rowid();
                tx.execute("INSERT INTO stats (user_id) VALUES (?1)", [id])?;
                id
            }
        };
        tx.commit()?;
        Ok(id)
    }

    pub fn delete_user(&self, id: i64) -> rusqlite::Result<bool> {
        Ok(self.conn.execute("DELETE FROM users WHERE id = ?1", [id])? > 0)
    }

    pub fn create_session(
        &self,
        token_hash: &[u8],
        user_id: i64,
        expires_at: i64,
    ) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO sessions (token_hash, user_id, expires_at) VALUES (?1, ?2, ?3)",
            params![token_hash, user_id, expires_at],
        )?;
        Ok(())
    }

    /// `(user_id, expires_at)` for a session token hash, expired or not.
    pub fn session(&self, token_hash: &[u8]) -> rusqlite::Result<Option<(i64, i64)>> {
        optional(self.conn.query_row(
            "SELECT user_id, expires_at FROM sessions WHERE token_hash = ?1",
            [token_hash],
            |r| Ok((r.get(0)?, r.get(1)?)),
        ))
    }

    pub fn delete_session(&self, token_hash: &[u8]) -> rusqlite::Result<()> {
        self.conn
            .execute("DELETE FROM sessions WHERE token_hash = ?1", [token_hash])?;
        Ok(())
    }

    pub fn set_nickname(&self, user_id: i64, nickname: &str) -> rusqlite::Result<bool> {
        Ok(self.conn.execute(
            "UPDATE users SET nickname = ?2 WHERE id = ?1",
            params![user_id, nickname],
        )? > 0)
    }

    pub fn profile(&self, user_id: i64) -> rusqlite::Result<Option<Profile>> {
        optional(self.conn.query_row(
            "SELECT u.id, u.nickname, s.games, s.firsts, s.rank_sum FROM users u              JOIN stats s ON s.user_id = u.id WHERE u.id = ?1",
            [user_id],
            |r| {
                Ok(Profile {
                    id: r.get(0)?,
                    nickname: r.get(1)?,
                    games: r.get(2)?,
                    firsts: r.get(3)?,
                    rank_sum: r.get(4)?,
                })
            },
        ))
    }

    /// Add one finished game for each `(user_id, rank)` in a single transaction.
    pub fn record_game(&self, results: &[(i64, u8)], played_at: i64) -> rusqlite::Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        for &(user_id, rank) in results {
            tx.execute(
                "UPDATE stats SET games = games + 1, firsts = firsts + ?2, \
                 rank_sum = rank_sum + ?3, last_played_at = ?4 WHERE user_id = ?1",
                params![user_id, i64::from(rank == 1), i64::from(rank), played_at],
            )?;
        }
        tx.commit()
    }

    pub fn user_count(&self) -> rusqlite::Result<i64> {
        self.conn
            .query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &[u8] = b"test-hmac-key-0123456789abcdef!!";

    fn tmp_db(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("trickcal-db-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d.join("t.db")
    }

    fn count(db: &Db, sql: &str) -> i64 {
        db.conn.query_row(sql, [], |r| r.get(0)).unwrap()
    }

    #[test]
    fn migrations_apply_and_reopen_is_idempotent() {
        let p = tmp_db("mig");
        let mut db = Db::open(&p).unwrap();
        assert_eq!(db.schema_version().unwrap(), MIGRATIONS.len() as i64);
        let id = db.find_or_create_user("google", "1", KEY).unwrap();
        drop(db);
        let mut db = Db::open(&p).unwrap();
        assert_eq!(db.schema_version().unwrap(), MIGRATIONS.len() as i64);
        assert_eq!(db.find_or_create_user("google", "1", KEY).unwrap(), id);
    }

    #[test]
    fn same_id_same_user_different_provider_different_user() {
        let mut db = Db::open(&tmp_db("ident")).unwrap();
        let a = db.find_or_create_user("google", "42", KEY).unwrap();
        let b = db.find_or_create_user("google", "42", KEY).unwrap();
        let c = db.find_or_create_user("kakao", "42", KEY).unwrap();
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert_eq!(count(&db, "SELECT COUNT(*) FROM stats"), 2);
        let stored: String = db
            .conn
            .query_row("SELECT account_key FROM users WHERE id = ?1", [a], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(stored.len(), 64);
    }

    #[test]
    fn delete_user_cascades() {
        let mut db = Db::open(&tmp_db("del")).unwrap();
        let id = db.find_or_create_user("google", "7", KEY).unwrap();
        db.conn
            .execute(
                "INSERT INTO sessions (token_hash, user_id, expires_at) VALUES (x'01', ?1, 1)",
                [id],
            )
            .unwrap();
        assert!(db.delete_user(id).unwrap());
        assert_eq!(count(&db, "SELECT COUNT(*) FROM stats"), 0);
        assert_eq!(count(&db, "SELECT COUNT(*) FROM sessions"), 0);
        assert_eq!(count(&db, "SELECT COUNT(*) FROM users"), 0);
    }
}
