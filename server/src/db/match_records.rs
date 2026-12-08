//! Per-match profile records (one row per account seat) and the high-han win log.

use super::{Db, Result};
use crate::match_stats::{HighHanWin, SeatCounters};
use rusqlite::{params, types::Type};

pub struct NewMatchRecord<'a> {
    pub user_id: i64,
    pub ended_at: i64,
    pub hanchan: bool,
    pub human_only: bool,
    pub apostle: Option<&'a str>,
    pub place: u8,
    pub final_score: i64,
    pub left_early: bool,
    pub counters: &'a SeatCounters,
}

/// `length`: `Some(true)` = hanchan only, `Some(false)` = east-only, `None` = both.
pub struct RecordFilter {
    pub human_only: bool,
    pub length: Option<bool>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StoredRecord {
    pub ended_at: i64,
    pub hanchan: bool,
    pub human_only: bool,
    pub apostle: Option<String>,
    pub place: u8,
    pub final_score: i64,
    pub left_early: bool,
    pub counters: SeatCounters,
}

fn to_sql_err(e: serde_json::Error) -> rusqlite::Error {
    rusqlite::Error::ToSqlConversionFailure(Box::new(e))
}

fn from_sql_err(idx: usize, e: serde_json::Error) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(idx, Type::Text, Box::new(e))
}

impl Db {
    pub fn insert_match_record(&self, rec: &NewMatchRecord) -> Result<()> {
        let counters_json = serde_json::to_string(rec.counters).map_err(to_sql_err)?;
        self.conn.execute(
            "INSERT INTO match_records (user_id, ended_at, hanchan, human_only, apostle,              place, final_score, left_early, counters_json)              VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                rec.user_id,
                rec.ended_at,
                rec.hanchan,
                rec.human_only,
                rec.apostle,
                rec.place,
                rec.final_score,
                rec.left_early,
                counters_json
            ],
        )?;
        Ok(())
    }

    /// The user's records matching `filter`, oldest first.
    /// Total `match_records` rows across all users (integration-test check).
    #[doc(hidden)]
    pub fn match_record_total(&self) -> Result<i64> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM match_records", [], |r| r.get(0))?)
    }

    pub fn match_records(&self, user_id: i64, filter: &RecordFilter) -> Result<Vec<StoredRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT ended_at, hanchan, human_only, apostle, place, final_score, left_early,              counters_json FROM match_records              WHERE user_id = ?1 AND (?2 = 0 OR human_only = 1)              AND (?3 IS NULL OR hanchan = ?3)              ORDER BY ended_at ASC, id ASC",
        )?;
        let rows = stmt.query_map(params![user_id, filter.human_only, filter.length], |r| {
            let json: String = r.get(7)?;
            Ok(StoredRecord {
                ended_at: r.get(0)?,
                hanchan: r.get(1)?,
                human_only: r.get(2)?,
                apostle: r.get(3)?,
                place: r.get(4)?,
                final_score: r.get(5)?,
                left_early: r.get(6)?,
                counters: serde_json::from_str(&json).map_err(|e| from_sql_err(7, e))?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    pub fn insert_high_han_win(
        &self,
        user_id: i64,
        won_at: i64,
        apostle: Option<&str>,
        win: &HighHanWin,
    ) -> Result<()> {
        let detail = serde_json::json!({
            "yaku": win.yaku,
            "hand": win.hand,
            "melds": win.melds,
        });
        self.conn.execute(
            "INSERT INTO high_han_wins (user_id, won_at, apostle, han, fu, points, detail_json)              VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                user_id,
                won_at,
                apostle,
                win.han,
                win.fu,
                win.points,
                detail.to_string()
            ],
        )?;
        Ok(())
    }

    /// Newest high-han wins first, as JSON objects for operator review.
    pub fn recent_high_han_wins(&self, limit: usize) -> Result<Vec<serde_json::Value>> {
        let mut stmt = self.conn.prepare(
            "SELECT user_id, won_at, apostle, han, fu, points, detail_json FROM high_han_wins              ORDER BY won_at DESC, id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map([limit as i64], |r| {
            let json: String = r.get(6)?;
            let detail: serde_json::Value =
                serde_json::from_str(&json).map_err(|e| from_sql_err(6, e))?;
            Ok(serde_json::json!({
                "user_id": r.get::<_, i64>(0)?,
                "won_at": r.get::<_, i64>(1)?,
                "apostle": r.get::<_, Option<String>>(2)?,
                "han": r.get::<_, i64>(3)?,
                "fu": r.get::<_, i64>(4)?,
                "points": r.get::<_, i64>(5)?,
                "detail": detail,
            }))
        })?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::match_stats::{HighHanWin, SeatCounters};
    use engine::{
        hand::Meld,
        tile::{Seat, TileId},
    };

    const KEY: [u8; 32] = [7; 32];

    fn rec<'a>(
        user_id: i64,
        ended_at: i64,
        hanchan: bool,
        human_only: bool,
        counters: &'a SeatCounters,
    ) -> NewMatchRecord<'a> {
        NewMatchRecord {
            user_id,
            ended_at,
            hanchan,
            human_only,
            apostle: Some("a"),
            place: 2,
            final_score: 25000,
            left_early: false,
            counters,
        }
    }

    #[test]
    fn insert_and_filter_records() {
        let db = Db::open_in_memory(KEY).unwrap();
        let uid = db.find_or_create_user("google", "x", "n", 0).unwrap();
        let c = SeatCounters {
            rounds: 8,
            riichi: 3,
            ..Default::default()
        };
        db.insert_match_record(&rec(uid, 30, true, false, &c))
            .unwrap();
        db.insert_match_record(&rec(uid, 10, false, true, &c))
            .unwrap();
        db.insert_match_record(&rec(uid, 20, true, true, &c))
            .unwrap();
        let n = |human_only, length| {
            db.match_records(uid, &RecordFilter { human_only, length })
                .unwrap()
                .len()
        };
        assert_eq!(n(false, None), 3);
        assert_eq!(n(true, None), 2);
        assert_eq!(n(false, Some(true)), 2);
        assert_eq!(n(true, Some(true)), 1);
        let all = db
            .match_records(
                uid,
                &RecordFilter {
                    human_only: false,
                    length: None,
                },
            )
            .unwrap();
        let times: Vec<i64> = all.iter().map(|r| r.ended_at).collect();
        assert_eq!(times, vec![10, 20, 30]);
        assert_eq!(all[0].counters, c);
        assert_eq!(all[0].apostle.as_deref(), Some("a"));
        assert!(!all[0].hanchan && all[0].human_only);
    }

    #[test]
    fn high_han_win_roundtrip() {
        let db = Db::open_in_memory(KEY).unwrap();
        let uid = db.find_or_create_user("google", "x", "n", 0).unwrap();
        let win = HighHanWin {
            seat: 0,
            han: 13,
            fu: 30,
            points: 32000,
            yaku: vec![("riichi".to_string(), 1)],
            hand: vec![TileId(0), TileId(1)],
            melds: vec![Meld::Pon {
                tiles: [TileId(0), TileId(1), TileId(2)],
                called: TileId(2),
                from: Seat(1),
            }],
        };
        db.insert_high_han_win(uid, 100, Some("a"), &win).unwrap();
        let win2 = HighHanWin { han: 14, ..win };
        db.insert_high_han_win(uid, 200, None, &win2).unwrap();
        let recent = db.recent_high_han_wins(10).unwrap();
        assert_eq!(recent.len(), 2);
        assert_eq!(recent[0]["won_at"], 200);
        assert_eq!(recent[0]["han"], 14);
        assert_eq!(recent[0]["user_id"], uid);
        assert!(recent[0]["apostle"].is_null());
        assert_eq!(recent[1]["apostle"], "a");
        assert_eq!(recent[1]["fu"], 30);
        assert_eq!(recent[1]["points"], 32000);
        assert_eq!(recent[1]["detail"]["yaku"][0][0], "riichi");
        assert!(recent[1]["detail"]["hand"].is_array());
        assert!(recent[1]["detail"]["melds"].is_array());
        assert_eq!(db.recent_high_han_wins(1).unwrap().len(), 1);
    }
}
