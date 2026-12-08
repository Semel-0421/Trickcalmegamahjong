//! SQLite persistence for accounts, stats and sessions.

use hmac::{Hmac, KeyInit, Mac};
use rand::{TryRng, rngs::SysRng};
use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub mod match_records;
pub mod progress;

const MIGRATIONS: &[(i64, &str)] = &[
    (1, include_str!("migrations/0001_accounts.sql")),
    (2, include_str!("migrations/0002_progress.sql")),
    (3, include_str!("migrations/0003_outside_match.sql")),
    (4, include_str!("migrations/0004_rank_reward_clarity.sql")),
    (5, include_str!("migrations/0005_achievements.sql")),
    (6, include_str!("migrations/0006_leader_dan.sql")),
    (7, include_str!("migrations/0007_match_records.sql")),
];

#[derive(Debug)]
pub enum DbError {
    Sql(rusqlite::Error),
    Io(std::io::Error),
    Rng,
}

impl From<rusqlite::Error> for DbError {
    fn from(e: rusqlite::Error) -> Self {
        Self::Sql(e)
    }
}

impl From<std::io::Error> for DbError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

impl std::fmt::Display for DbError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Sql(e) => write!(f, "sqlite: {e}"),
            Self::Io(e) => write!(f, "io: {e}"),
            Self::Rng => write!(f, "random source failed"),
        }
    }
}

impl std::error::Error for DbError {}

pub type Result<T> = std::result::Result<T, DbError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: i64,
    pub provider: String,
    pub nickname: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stats {
    pub games: i64,
    pub firsts: i64,
    pub rank_sum: i64,
    pub last_played_at: Option<i64>,
}

/// Default database file under the trickcal-admin data directory.
pub fn default_db_path() -> PathBuf {
    crate::secrets::admin_dir().join("data").join("trickcal.db")
}

pub struct Db {
    conn: Connection,
    hmac_key: [u8; 32],
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_hex(data: &[u8]) -> String {
    hex(&Sha256::digest(data))
}

impl Db {
    /// Opens (creating parent dirs) and migrates the database at `path`.
    pub fn open(path: &Path, hmac_key: [u8; 32]) -> Result<Self> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        Self::init(Connection::open(path)?, hmac_key)
    }

    pub fn open_in_memory(hmac_key: [u8; 32]) -> Result<Self> {
        Self::init(Connection::open_in_memory()?, hmac_key)
    }

    fn init(conn: Connection, hmac_key: [u8; 32]) -> Result<Self> {
        // journal_mode returns a row; in-memory databases report "memory".
        conn.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))?;
        conn.pragma_update(None, "foreign_keys", true)?;
        let db = Self { conn, hmac_key };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> Result<()> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_version (version INTEGER PRIMARY KEY)",
        )?;
        let current: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_version",
            [],
            |r| r.get(0),
        )?;
        for (version, sql) in MIGRATIONS.iter().filter(|(v, _)| *v > current) {
            let tx = self.conn.unchecked_transaction()?;
            tx.execute_batch(sql)?;
            tx.execute(
                "INSERT INTO schema_version (version) VALUES (?1)",
                [version],
            )?;
            tx.commit()?;
        }
        Ok(())
    }

    pub fn schema_version(&self) -> Result<i64> {
        Ok(self.conn.query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_version",
            [],
            |r| r.get(0),
        )?)
    }

    fn account_key(&self, provider: &str, provider_user_id: &str) -> String {
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(&self.hmac_key)
            .expect("hmac accepts any key length");
        mac.update(format!("{provider}:{provider_user_id}").as_bytes());
        hex(&mac.finalize().into_bytes())
    }

    /// Returns the user id for this provider account, creating it on first login.
    /// Only the HMAC account key is stored, never the raw provider id.
    pub fn find_or_create_user(
        &self,
        provider: &str,
        provider_user_id: &str,
        default_nickname: &str,
        now: i64,
    ) -> Result<i64> {
        let key = self.account_key(provider, provider_user_id);
        if let Some(id) = self
            .conn
            .query_row("SELECT id FROM users WHERE account_key = ?1", [&key], |r| {
                r.get(0)
            })
            .optional()?
        {
            return Ok(id);
        }
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO users (provider, account_key, nickname, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![provider, key, default_nickname, now],
        )?;
        let id = tx.last_insert_rowid();
        tx.execute("INSERT INTO stats (user_id) VALUES (?1)", [id])?;
        tx.execute("INSERT INTO progress (user_id) VALUES (?1)", [id])?;
        tx.commit()?;
        Ok(id)
    }

    /// Creates a session and returns the raw token (hex of 32 random bytes).
    /// Only its SHA-256 hash is stored.
    pub fn create_session(&self, user_id: i64, ttl: Duration, now: i64) -> Result<String> {
        let mut bytes = [0u8; 32];
        SysRng
            .try_fill_bytes(&mut bytes)
            .map_err(|_| DbError::Rng)?;
        let token = hex(&bytes);
        let expires = now.saturating_add(ttl.as_secs() as i64);
        self.conn.execute(
            "INSERT INTO sessions (token_hash, user_id, expires_at) VALUES (?1, ?2, ?3)",
            params![sha256_hex(token.as_bytes()), user_id, expires],
        )?;
        Ok(token)
    }

    /// The user for a live session; expired or unknown tokens give `None`.
    pub fn user_for_session(&self, token: &str, now: i64) -> Result<Option<User>> {
        Ok(self
            .conn
            .query_row(
                "SELECT u.id, u.provider, u.nickname FROM sessions s \
                 JOIN users u ON u.id = s.user_id \
                 WHERE s.token_hash = ?1 AND s.expires_at > ?2",
                params![sha256_hex(token.as_bytes()), now],
                |r| {
                    Ok(User {
                        id: r.get(0)?,
                        provider: r.get(1)?,
                        nickname: r.get(2)?,
                    })
                },
            )
            .optional()?)
    }

    pub fn set_nickname(&self, id: i64, nickname: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE users SET nickname = ?2 WHERE id = ?1",
            params![id, nickname],
        )?;
        Ok(())
    }

    pub fn delete_session(&self, token: &str) -> Result<()> {
        self.conn.execute(
            "DELETE FROM sessions WHERE token_hash = ?1",
            [sha256_hex(token.as_bytes())],
        )?;
        Ok(())
    }

    /// Deletes the account; stats, sessions and progress cascade.
    pub fn delete_user(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM users WHERE id = ?1", [id])?;
        Ok(())
    }

    /// Records a finished game; `rank` is 1..=4 (other values are ignored).
    pub fn record_game(&self, user_id: i64, rank: u8, now: i64) -> Result<()> {
        if !(1..=4).contains(&rank) {
            return Ok(());
        }
        self.conn.execute(
            "UPDATE stats SET games = games + 1, firsts = firsts + ?2, \
             rank_sum = rank_sum + ?3, last_played_at = ?4 WHERE user_id = ?1",
            params![user_id, i64::from(rank == 1), i64::from(rank), now],
        )?;
        Ok(())
    }

    pub fn stats(&self, user_id: i64) -> Result<Option<Stats>> {
        Ok(self
            .conn
            .query_row(
                "SELECT games, firsts, rank_sum, last_played_at FROM stats WHERE user_id = ?1",
                [user_id],
                |r| {
                    Ok(Stats {
                        games: r.get(0)?,
                        firsts: r.get(1)?,
                        rank_sum: r.get(2)?,
                        last_played_at: r.get(3)?,
                    })
                },
            )
            .optional()?)
    }

    #[cfg(test)]
    fn count(&self, table: &str, user_id: i64) -> Result<i64> {
        Ok(self.conn.query_row(
            &format!("SELECT COUNT(*) FROM {table} WHERE user_id = ?1"),
            [user_id],
            |r| r.get(0),
        )?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: [u8; 32] = [7; 32];

    fn tmp_db(name: &str) -> PathBuf {
        let dir = tempfile::Builder::new()
            .prefix(name)
            .tempdir()
            .unwrap()
            .keep();
        dir.join("data").join("t.db")
    }

    #[test]
    fn migrations_are_idempotent() {
        let path = tmp_db("db-mig");
        let expected = MIGRATIONS.len() as i64;
        let v = Db::open(&path, KEY).unwrap().schema_version().unwrap();
        assert_eq!(v, expected);
        let db = Db::open(&path, KEY).unwrap();
        assert_eq!(db.schema_version().unwrap(), expected);
        let rows: i64 = db
            .conn
            .query_row("SELECT COUNT(*) FROM schema_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(rows, expected);
    }

    #[test]
    fn rank_migration_reuses_accumulated_leader_points() {
        let path = tmp_db("db-leader-dan");
        let fixtures = [
            (5, 499, 5, 499),
            (5, 500, 6, 250),
            (5, 800, 7, 300),
            (5, 2500, 14, 250),
            (5, 3000, 14, 750),
            (4, 480, 4, 480),
        ];
        let db = Db::open(&path, KEY).unwrap();
        let mut ids = Vec::new();
        for (index, (stage, points, _, _)) in fixtures.iter().copied().enumerate() {
            let uid = db
                .find_or_create_user("google", &format!("user{index}"), "tester", 1)
                .unwrap();
            db.conn
                .execute(
                    "UPDATE progress SET rank_stage = ?1, rank_points = ?2 WHERE user_id = ?3",
                    params![stage, points, uid],
                )
                .unwrap();
            ids.push(uid);
        }
        db.conn
            .execute("DELETE FROM schema_version WHERE version >= 6", [])
            .unwrap();
        drop(db);
        let db = Db::open(&path, KEY).unwrap();
        for (uid, (_, _, stage, points)) in ids.into_iter().zip(fixtures) {
            let progress = db.progress(uid).unwrap().unwrap();
            assert_eq!((progress.rank_stage, progress.rank_points), (stage, points));
        }
    }

    #[test]
    fn same_provider_id_same_user_and_no_raw_id_stored() {
        let path = tmp_db("db-raw");
        let raw = "RAW-PROVIDER-ID-1234567890";
        {
            let db = Db::open(&path, KEY).unwrap();
            let a = db.find_or_create_user("google", raw, "nick", 1).unwrap();
            let b = db.find_or_create_user("google", raw, "other", 2).unwrap();
            assert_eq!(a, b);
            let c = db.find_or_create_user("kakao", raw, "nick", 3).unwrap();
            assert_ne!(a, c);
            db.conn
                .execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")
                .unwrap();
        }
        for entry in std::fs::read_dir(path.parent().unwrap()).unwrap() {
            let bytes = std::fs::read(entry.unwrap().path()).unwrap();
            assert!(!bytes.windows(raw.len()).any(|w| w == raw.as_bytes()));
        }
    }

    #[test]
    fn session_round_trip_and_expiry() {
        let db = Db::open_in_memory(KEY).unwrap();
        let id = db.find_or_create_user("google", "x", "nick", 0).unwrap();
        let token = db
            .create_session(id, Duration::from_secs(100), 1000)
            .unwrap();
        assert_eq!(token.len(), 64);
        let hash_stored: i64 = db
            .conn
            .query_row(
                "SELECT COUNT(*) FROM sessions WHERE token_hash = ?1",
                [&token],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(hash_stored, 0);
        let user = db.user_for_session(&token, 1050).unwrap().unwrap();
        assert_eq!(user.id, id);
        assert_eq!(user.nickname, "nick");
        assert!(db.user_for_session(&token, 1100).unwrap().is_none());
        assert!(db.user_for_session("bogus", 1050).unwrap().is_none());
    }

    #[test]
    fn record_game_updates_stats() {
        let db = Db::open_in_memory(KEY).unwrap();
        let id = db.find_or_create_user("google", "x", "n", 0).unwrap();
        db.record_game(id, 1, 10).unwrap();
        db.record_game(id, 3, 20).unwrap();
        db.record_game(id, 9, 30).unwrap();
        assert_eq!(
            db.stats(id).unwrap(),
            Some(Stats {
                games: 2,
                firsts: 1,
                rank_sum: 4,
                last_played_at: Some(20)
            })
        );
    }

    #[test]
    fn delete_user_cascades() {
        let db = Db::open_in_memory(KEY).unwrap();
        let id = db.find_or_create_user("google", "x", "n", 0).unwrap();
        db.create_session(id, Duration::from_secs(10), 0).unwrap();
        db.record_game(id, 2, 5).unwrap();
        db.conn
            .execute(
                "INSERT INTO match_records (user_id, ended_at, hanchan, human_only, place, final_score, left_early, counters_json) VALUES (?1, 0, 0, 0, 1, 0, 0, '[]')",
                [id],
            )
            .unwrap();
        db.conn
            .execute(
                "INSERT INTO high_han_wins (user_id, won_at, han, fu, points, detail_json) VALUES (?1, 0, 13, 30, 0, '{}')",
                [id],
            )
            .unwrap();
        assert_eq!(db.count("stats", id).unwrap(), 1);
        assert_eq!(db.count("progress", id).unwrap(), 1);
        assert_eq!(db.count("sessions", id).unwrap(), 1);
        assert_eq!(db.count("match_records", id).unwrap(), 1);
        assert_eq!(db.count("high_han_wins", id).unwrap(), 1);
        db.delete_user(id).unwrap();
        for t in [
            "stats",
            "progress",
            "sessions",
            "match_records",
            "high_han_wins",
        ] {
            assert_eq!(db.count(t, id).unwrap(), 0, "{t}");
        }
        let users: i64 = db
            .conn
            .query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))
            .unwrap();
        assert_eq!(users, 0);
    }
}
