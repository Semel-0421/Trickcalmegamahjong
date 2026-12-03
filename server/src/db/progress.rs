//! Outside-match persistence: rank, currencies, daily missions, apostle unlocks, shop & equipment.

use super::{Db, DbError, Result};
use crate::economy::{CosmeticSlot, Currency, Economy, RankRulesSummary};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Progress {
    pub rank_stage: i64,
    pub rank_points: i64,
    pub gold: i64,
    pub stickers: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Equipped {
    pub tile_back: Option<String>,
    pub table_mat: Option<String>,
    pub title: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DailyMissionState {
    pub id: String,
    pub label: String,
    pub count: i64,
    pub target: i64,
    pub claimed: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ApostleQuestState {
    pub apostle: String,
    pub grade: u8,
    pub difficulty: String,
    pub description: String,
    pub count: i64,
    pub target: i64,
    pub sticker_price: i64,
    pub unlocked: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct AchievementState {
    pub id: String,
    pub name: String,
    pub meme: String,
    pub description: String,
    pub count: i64,
    pub target: i64,
    pub reward_gold: i64,
    pub reward_stickers: i64,
    pub unlocked: bool,
    pub claimed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AchievementClaimResult {
    pub claimed_count: usize,
    pub gold_gained: i64,
    pub stickers_gained: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct LastMatchReward {
    pub at_unix: i64,
    pub placement: u8,
    pub is_hanchan: bool,
    pub all_human: bool,
    pub prev_stage: i64,
    pub prev_rank_name: String,
    pub prev_points: i64,
    pub rank_delta: i64,
    pub new_stage: i64,
    pub new_rank_name: String,
    pub new_points: i64,
    pub promoted: bool,
    pub demoted: bool,
    pub gold_gained: i64,
    pub stickers_gained: i64,
    pub newly_unlocked: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FullProgress {
    pub rank_stage: i64,
    pub rank_name: String,
    pub rank_points: i64,
    pub next_promo_points: Option<i64>,
    pub gold: i64,
    pub stickers: i64,
    pub day_kst: String,
    pub bot_games_rewarded_today: i64,
    pub bot_daily_game_cap: i64,
    pub first_win_sticker_claimed: bool,
    pub daily_missions: Vec<DailyMissionState>,
    pub daily_bonus_claimed: bool,
    pub rank_rules: RankRulesSummary,
    pub last_match_reward: Option<LastMatchReward>,
    pub unlocked_apostles: Vec<String>,
    pub quests: Vec<ApostleQuestState>,
    pub achievements: Vec<AchievementState>,
    pub inventory: Vec<String>,
    pub equipped: Equipped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ClaimResult {
    pub missions_claimed: usize,
    pub bonus_claimed: bool,
    pub gold_gained: i64,
    pub stickers_gained: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MatchRewardSummary {
    pub rank_delta: i64,
    pub rank_stage: i64,
    pub rank_points: i64,
    pub gold_gained: i64,
    pub stickers_gained: i64,
    pub newly_unlocked: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionError {
    NotFound,
    AlreadyOwned,
    InsufficientFunds,
    NotOwned,
}

/// Convert UNIX epoch seconds to a KST (`UTC+9`) calendar date string `YYYY-MM-DD`.
pub fn kst_day_string(unix_secs: i64) -> String {
    let kst_secs = unix_secs.saturating_add(9 * 3600);
    let z = kst_secs.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    format!("{year:04}-{m:02}-{d:02}")
}

impl Db {
    pub fn progress(&self, user_id: i64) -> Result<Option<Progress>> {
        Ok(self
            .conn
            .query_row(
                "SELECT rank_stage, rank_points, gold, stickers FROM progress WHERE user_id = ?1",
                [user_id],
                |r| {
                    Ok(Progress {
                        rank_stage: r.get(0)?,
                        rank_points: r.get(1)?,
                        gold: r.get(2)?,
                        stickers: r.get(3)?,
                    })
                },
            )
            .optional()?)
    }

    pub fn equipped(&self, user_id: i64) -> Result<Equipped> {
        Ok(self
            .conn
            .query_row(
                "SELECT tile_back, table_mat, title FROM equipped WHERE user_id = ?1",
                [user_id],
                |r| {
                    Ok(Equipped {
                        tile_back: r.get(0)?,
                        table_mat: r.get(1)?,
                        title: r.get(2)?,
                    })
                },
            )
            .optional()?
            .unwrap_or(Equipped {
                tile_back: None,
                table_mat: None,
                title: None,
            }))
    }

    pub fn unlocked_apostles(&self, user_id: i64) -> Result<HashSet<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT apostle_id FROM unlocked_apostles WHERE user_id = ?1")?;
        let rows = stmt.query_map([user_id], |r| r.get::<_, String>(0))?;
        let mut out = HashSet::new();
        for row in rows {
            out.insert(row?);
        }
        Ok(out)
    }

    pub fn is_apostle_unlocked(
        &self,
        user_id: i64,
        economy: &Economy,
        apostle: &str,
    ) -> Result<bool> {
        if economy.is_starter_apostle(apostle) {
            return Ok(true);
        }
        let exists: Option<i64> = self
            .conn
            .query_row(
                "SELECT 1 FROM unlocked_apostles WHERE user_id = ?1 AND apostle_id = ?2",
                params![user_id, apostle],
                |r| r.get(0),
            )
            .optional()?;
        Ok(exists.is_some())
    }

    pub fn inventory(&self, user_id: i64) -> Result<HashSet<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT item_id FROM inventory WHERE user_id = ?1")?;
        let rows = stmt.query_map([user_id], |r| r.get::<_, String>(0))?;
        let mut out = HashSet::new();
        for row in rows {
            out.insert(row?);
        }
        Ok(out)
    }

    /// Settle rank points, gold (respecting bot daily cap), daily 1st-place sticker,
    /// daily missions, apostle quests, and persist `LastMatchReward`.
    #[allow(clippy::too_many_arguments)]
    pub fn settle_match_progress(
        &self,
        user_id: i64,
        economy: &Economy,
        rank_place: u8,
        is_hanchan: bool,
        has_bots: bool,
        mission_deltas: &[(&str, i64)],
        quest_deltas: &[(&str, i64)],
        now: i64,
    ) -> Result<MatchRewardSummary> {
        let Some(mut prog) = self.progress(user_id)? else {
            return Ok(MatchRewardSummary {
                rank_delta: 0,
                rank_stage: 0,
                rank_points: 0,
                gold_gained: 0,
                stickers_gained: 0,
                newly_unlocked: vec![],
            });
        };
        let placement = if (1..=4).contains(&rank_place) {
            rank_place
        } else {
            4
        };
        let place_idx = usize::from(placement - 1);
        let all_human = !has_bots;
        let day_kst = kst_day_string(now);

        // 1. Rank points & promotion/demotion
        let prev_stage = prog.rank_stage;
        let stage_def = economy.rank_stage(prev_stage);
        let prev_rank_name = stage_def.name.clone();
        let prev_points = prog.rank_points;
        let deltas = if is_hanchan {
            stage_def
                .deltas_hanchan
                .unwrap_or(economy.config.rank_deltas_hanchan)
        } else {
            stage_def.deltas_tonpu.unwrap_or(economy.config.rank_deltas)
        };
        let mut rank_delta = 0;
        let mut promoted = false;
        let mut demoted = false;
        if all_human || stage_def.bot_allowed {
            let raw = deltas[place_idx];
            rank_delta = if !stage_def.demote_allowed && raw < 0 {
                0
            } else {
                raw
            };
            prog.rank_points = prog.rank_points.saturating_add(rank_delta);
            if let Some(promo) = stage_def.promo_points
                && prog.rank_points >= promo
                && (prog.rank_stage as usize + 1) < economy.config.ranks.len()
            {
                prog.rank_stage += 1;
                prog.rank_points = economy.rank_stage(prog.rank_stage).start_points;
                promoted = true;
            }
            if !promoted && prog.rank_points < 0 {
                if stage_def.demote_allowed && prog.rank_stage > 0 {
                    prog.rank_stage -= 1;
                    prog.rank_points = economy.rank_stage(prog.rank_stage).start_points;
                    demoted = true;
                } else {
                    prog.rank_points = 0;
                }
            }
        }
        let new_stage = prog.rank_stage;
        let new_rank_name = economy.rank_stage(new_stage).name.clone();
        let new_points = prog.rank_points;

        // 2. Gold (enforce bot daily cap when bots are present)
        let mut gold_gained = economy.config.gold.by_rank[place_idx];
        if has_bots {
            let rewarded: i64 = self
                .conn
                .query_row(
                    "SELECT games_rewarded FROM bot_gold_daily WHERE user_id = ?1 AND day_kst = ?2",
                    params![user_id, day_kst],
                    |r| r.get(0),
                )
                .optional()?
                .unwrap_or(0);
            if rewarded >= economy.config.gold.bot_daily_game_cap {
                gold_gained = 0;
            } else {
                self.conn.execute(
                    "INSERT INTO bot_gold_daily (user_id, day_kst, games_rewarded) VALUES (?1, ?2, 1) \
                     ON CONFLICT(user_id, day_kst) DO UPDATE SET games_rewarded = games_rewarded + 1",
                    params![user_id, day_kst],
                )?;
            }
        }
        prog.gold += gold_gained;

        // 2b. Daily 1st-place sticker (once per KST day, including bot matches)
        let mut stickers_gained = 0;
        let first_win_stickers = economy.config.daily_missions.first_place_daily_stickers;
        if rank_place == 1 && first_win_stickers > 0 {
            let inserted = self.conn.execute(
                "INSERT OR IGNORE INTO daily_first_win_claims (user_id, day_kst) VALUES (?1, ?2)",
                params![user_id, day_kst],
            )?;
            if inserted > 0 {
                stickers_gained = first_win_stickers;
                prog.stickers += stickers_gained;
            }
        }

        // 3. Daily missions & achievement deltas (prefixed with "ach:", "ach_if_1st:", "ach_yaku:")
        let mut yaku_seen_changed = false;
        for &(mission_id, delta) in mission_deltas {
            if delta <= 0 {
                continue;
            }
            if let Some(ach_id) = mission_id.strip_prefix("ach:") {
                self.upsert_achievement(user_id, economy, ach_id, delta, now)?;
            } else if let Some(ach_id) = mission_id.strip_prefix("ach_if_1st:") {
                if rank_place == 1 {
                    self.upsert_achievement(user_id, economy, ach_id, delta, now)?;
                }
            } else if let Some(yaku_name) = mission_id.strip_prefix("ach_yaku:") {
                let inserted = self.conn.execute(
                    "INSERT OR IGNORE INTO achievement_yaku_seen (user_id, yaku_name) VALUES (?1, ?2)",
                    params![user_id, yaku_name],
                )?;
                if inserted > 0 {
                    yaku_seen_changed = true;
                }
            } else {
                self.conn.execute(
                    "INSERT INTO daily_missions (user_id, day_kst, mission_id, count, claimed) VALUES (?1, ?2, ?3, ?4, 0) \
                     ON CONFLICT(user_id, day_kst, mission_id) DO UPDATE SET count = count + ?4",
                    params![user_id, day_kst, mission_id, delta],
                )?;
            }
        }
        if yaku_seen_changed {
            let distinct_yaku: i64 = self.conn.query_row(
                "SELECT COUNT(*) FROM achievement_yaku_seen WHERE user_id = ?1",
                [user_id],
                |r| r.get(0),
            )?;
            self.set_achievement_min_count(user_id, economy, "Q11", distinct_yaku, now)?;
        }
        self.update_play_streak(user_id, economy, &day_kst, now)?;

        // 4. Apostle quest progress & auto-unlock
        let mut newly_unlocked = Vec::new();
        let unlocked = self.unlocked_apostles(user_id)?;
        for &(apostle, delta) in quest_deltas {
            if delta <= 0 || unlocked.contains(apostle) || economy.is_starter_apostle(apostle) {
                continue;
            }
            let Some(def) = economy.quests.get(apostle) else {
                continue;
            };
            self.conn.execute(
                "INSERT INTO apostle_quest_progress (user_id, apostle_id, count) VALUES (?1, ?2, ?3) \
                 ON CONFLICT(user_id, apostle_id) DO UPDATE SET count = count + ?3",
                params![user_id, apostle, delta],
            )?;
            let total: i64 = self.conn.query_row(
                "SELECT count FROM apostle_quest_progress WHERE user_id = ?1 AND apostle_id = ?2",
                params![user_id, apostle],
                |r| r.get(0),
            )?;
            if total >= def.target {
                let inserted = self.conn.execute(
                    "INSERT OR IGNORE INTO unlocked_apostles (user_id, apostle_id, source, unlocked_at) \
                     VALUES (?1, ?2, 'quest', ?3)",
                    params![user_id, apostle, now],
                )?;
                if inserted > 0 {
                    newly_unlocked.push(apostle.to_string());
                }
            }
        }

        let last_match = LastMatchReward {
            at_unix: now,
            placement,
            is_hanchan,
            all_human,
            prev_stage,
            prev_rank_name,
            prev_points,
            rank_delta,
            new_stage,
            new_rank_name,
            new_points,
            promoted,
            demoted,
            gold_gained,
            stickers_gained,
            newly_unlocked: newly_unlocked.clone(),
        };
        let last_match_json = serde_json::to_string(&last_match).ok();

        self.conn.execute(
            "UPDATE progress SET rank_stage = ?2, rank_points = ?3, gold = ?4, stickers = ?5, last_match_json = ?6 WHERE user_id = ?1",
            params![
                user_id,
                prog.rank_stage,
                prog.rank_points,
                prog.gold,
                prog.stickers,
                last_match_json,
            ],
        )?;

        Ok(MatchRewardSummary {
            rank_delta,
            rank_stage: prog.rank_stage,
            rank_points: prog.rank_points,
            gold_gained,
            stickers_gained,
            newly_unlocked,
        })
    }

    /// Claim all completed daily missions and the all-clear bonus if eligible.
    pub fn claim_daily_missions(
        &self,
        user_id: i64,
        day_kst: &str,
        economy: &Economy,
    ) -> Result<ClaimResult> {
        let mut missions_claimed = 0usize;
        let mut gold_gained = 0i64;
        let mut stickers_gained = 0i64;
        let mut all_done = true;

        for def in &economy.config.daily_missions.items {
            let row: Option<(i64, i64)> = self
                .conn
                .query_row(
                    "SELECT count, claimed FROM daily_missions WHERE user_id = ?1 AND day_kst = ?2 AND mission_id = ?3",
                    params![user_id, day_kst, def.id],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            let (count, claimed) = row.unwrap_or((0, 0));
            if count < def.target {
                all_done = false;
                continue;
            }
            if claimed == 0 {
                self.conn.execute(
                    "UPDATE daily_missions SET claimed = 1 WHERE user_id = ?1 AND day_kst = ?2 AND mission_id = ?3",
                    params![user_id, day_kst, def.id],
                )?;
                missions_claimed += 1;
                gold_gained += economy.config.daily_missions.per_mission_gold;
            }
        }

        let mut bonus_claimed = false;
        if all_done {
            let inserted = self.conn.execute(
                "INSERT OR IGNORE INTO daily_bonus_claims (user_id, day_kst) VALUES (?1, ?2)",
                params![user_id, day_kst],
            )?;
            if inserted > 0 {
                bonus_claimed = true;
                gold_gained += economy.config.daily_missions.all_clear_gold;
                stickers_gained += economy.config.daily_missions.all_clear_stickers;
            }
        }

        if gold_gained > 0 || stickers_gained > 0 {
            self.conn.execute(
                "UPDATE progress SET gold = gold + ?2, stickers = stickers + ?3 WHERE user_id = ?1",
                params![user_id, gold_gained, stickers_gained],
            )?;
        }

        Ok(ClaimResult {
            missions_claimed,
            bonus_claimed,
            gold_gained,
            stickers_gained,
        })
    }

    fn upsert_achievement(
        &self,
        user_id: i64,
        economy: &Economy,
        ach_id: &str,
        delta: i64,
        now: i64,
    ) -> Result<()> {
        let Some(def) = economy.achievements_by_id.get(ach_id) else {
            return Ok(());
        };
        if delta <= 0 {
            return Ok(());
        }
        self.conn.execute(
            "INSERT INTO achievement_progress (user_id, achievement_id, count, claimed, unlocked_at) \
             VALUES (?1, ?2, ?3, 0, CASE WHEN ?3 >= ?4 THEN ?5 ELSE NULL END) \
             ON CONFLICT(user_id, achievement_id) DO UPDATE SET \
                 count = MIN(count, 9223372036854775807 - ?3) + ?3, \
                 unlocked_at = COALESCE(unlocked_at, CASE WHEN count >= ?4 - ?3 THEN ?5 ELSE NULL END)",
            params![user_id, ach_id, delta, def.target, now],
        )?;
        Ok(())
    }

    fn set_achievement_min_count(
        &self,
        user_id: i64,
        economy: &Economy,
        ach_id: &str,
        value: i64,
        now: i64,
    ) -> Result<()> {
        let Some(def) = economy.achievements_by_id.get(ach_id) else {
            return Ok(());
        };
        if value <= 0 {
            return Ok(());
        }
        self.conn.execute(
            "INSERT INTO achievement_progress (user_id, achievement_id, count, claimed, unlocked_at) \
             VALUES (?1, ?2, ?3, 0, CASE WHEN ?3 >= ?4 THEN ?5 ELSE NULL END) \
             ON CONFLICT(user_id, achievement_id) DO UPDATE SET \
                 count = MAX(count, ?3), \
                 unlocked_at = COALESCE(unlocked_at, CASE WHEN MAX(count, ?3) >= ?4 THEN ?5 ELSE NULL END)",
            params![user_id, ach_id, value, def.target, now],
        )?;
        Ok(())
    }

    fn update_play_streak(
        &self,
        user_id: i64,
        economy: &Economy,
        day_kst: &str,
        now: i64,
    ) -> Result<()> {
        let prev: Option<(String, i64)> = self
            .conn
            .query_row(
                "SELECT last_day_kst, streak FROM achievement_play_streak WHERE user_id = ?1",
                [user_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let yesterday = kst_day_string(now.saturating_sub(86_400));
        let streak = match prev {
            Some((last, st)) if last == day_kst => st.max(1),
            Some((last, st)) if last == yesterday => st + 1,
            _ => 1,
        };
        self.conn.execute(
            "INSERT INTO achievement_play_streak (user_id, last_day_kst, streak) VALUES (?1, ?2, ?3) \
             ON CONFLICT(user_id) DO UPDATE SET last_day_kst = ?2, streak = ?3",
            params![user_id, day_kst, streak],
        )?;
        self.set_achievement_min_count(user_id, economy, "Q28", streak, now)
    }

    /// Claim all unlocked & unclaimed achievements (or a single achievement if `target_id` is given).
    pub fn claim_achievements(
        &self,
        user_id: i64,
        economy: &Economy,
        target_id: Option<&str>,
    ) -> std::result::Result<AchievementClaimResult, (ActionError, Option<DbError>)> {
        if let Some(id) = target_id
            && !economy.achievements_by_id.contains_key(id)
        {
            return Err((ActionError::NotFound, None));
        }

        let mut claimed_count = 0usize;
        let mut gold_gained = 0i64;
        let mut stickers_gained = 0i64;

        for def in &economy.achievements {
            if let Some(id) = target_id
                && def.id != id
            {
                continue;
            }
            let row: Option<(i64, i64)> = self
                .conn
                .query_row(
                    "SELECT count, claimed FROM achievement_progress WHERE user_id = ?1 AND achievement_id = ?2",
                    params![user_id, def.id],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()
                .map_err(|e| (ActionError::NotFound, Some(DbError::from(e))))?;
            let (count, claimed) = row.unwrap_or((0, 0));
            if count >= def.target && claimed == 0 {
                self.conn
                    .execute(
                        "UPDATE achievement_progress SET claimed = 1 WHERE user_id = ?1 AND achievement_id = ?2",
                        params![user_id, def.id],
                    )
                    .map_err(|e| (ActionError::NotFound, Some(DbError::from(e))))?;
                claimed_count += 1;
                gold_gained += def.reward_gold;
                stickers_gained += def.reward_stickers;
            }
        }

        if gold_gained > 0 || stickers_gained > 0 {
            self.conn
                .execute(
                    "UPDATE progress SET gold = gold + ?2, stickers = stickers + ?3 WHERE user_id = ?1",
                    params![user_id, gold_gained, stickers_gained],
                )
                .map_err(|e| (ActionError::NotFound, Some(DbError::from(e))))?;
        }

        Ok(AchievementClaimResult {
            claimed_count,
            gold_gained,
            stickers_gained,
        })
    }

    pub fn unlock_apostle_with_stickers(
        &self,
        user_id: i64,
        economy: &Economy,
        apostle: &str,
        now: i64,
    ) -> std::result::Result<(), (ActionError, Option<DbError>)> {
        if economy.is_starter_apostle(apostle) {
            return Err((ActionError::AlreadyOwned, None));
        }
        let Some(price) = economy.sticker_price_for_apostle(apostle) else {
            return Err((ActionError::NotFound, None));
        };
        let unlocked = self
            .is_apostle_unlocked(user_id, economy, apostle)
            .map_err(|e| (ActionError::NotFound, Some(e)))?;
        if unlocked {
            return Err((ActionError::AlreadyOwned, None));
        }
        let updated = self
            .conn
            .execute(
                "UPDATE progress SET stickers = stickers - ?2 WHERE user_id = ?1 AND stickers >= ?2",
                params![user_id, price],
            )
            .map_err(|e| (ActionError::InsufficientFunds, Some(DbError::from(e))))?;
        if updated == 0 {
            return Err((ActionError::InsufficientFunds, None));
        }
        self.conn
            .execute(
                "INSERT INTO unlocked_apostles (user_id, apostle_id, source, unlocked_at) VALUES (?1, ?2, 'stickers', ?3)",
                params![user_id, apostle, now],
            )
            .map_err(|e| (ActionError::AlreadyOwned, Some(DbError::from(e))))?;
        Ok(())
    }

    pub fn buy_shop_item(
        &self,
        user_id: i64,
        economy: &Economy,
        item_id: &str,
        now: i64,
    ) -> std::result::Result<(), (ActionError, Option<DbError>)> {
        let Some(item) = economy.shop_by_id.get(item_id) else {
            return Err((ActionError::NotFound, None));
        };
        let owned = self
            .inventory(user_id)
            .map_err(|e| (ActionError::NotFound, Some(e)))?
            .contains(item_id);
        if owned {
            return Err((ActionError::AlreadyOwned, None));
        }
        let sql = match item.currency {
            Currency::Gold => {
                "UPDATE progress SET gold = gold - ?2 WHERE user_id = ?1 AND gold >= ?2"
            }
            Currency::Stickers => {
                "UPDATE progress SET stickers = stickers - ?2 WHERE user_id = ?1 AND stickers >= ?2"
            }
        };
        let updated = self
            .conn
            .execute(sql, params![user_id, item.price])
            .map_err(|e| (ActionError::InsufficientFunds, Some(DbError::from(e))))?;
        if updated == 0 {
            return Err((ActionError::InsufficientFunds, None));
        }
        self.conn
            .execute(
                "INSERT INTO inventory (user_id, item_id, acquired_at) VALUES (?1, ?2, ?3)",
                params![user_id, item_id, now],
            )
            .map_err(|e| (ActionError::AlreadyOwned, Some(DbError::from(e))))?;
        Ok(())
    }

    pub fn equip_item(
        &self,
        user_id: i64,
        economy: &Economy,
        slot: CosmeticSlot,
        item_id: Option<&str>,
    ) -> std::result::Result<Equipped, (ActionError, Option<DbError>)> {
        if let Some(id) = item_id {
            let Some(item) = economy.shop_by_id.get(id) else {
                return Err((ActionError::NotFound, None));
            };
            if item.slot != slot {
                return Err((ActionError::NotFound, None));
            }
            let owned = self
                .inventory(user_id)
                .map_err(|e| (ActionError::NotOwned, Some(e)))?
                .contains(id);
            if !owned {
                return Err((ActionError::NotOwned, None));
            }
        }
        let col = slot.as_str();
        self.conn
            .execute(
                "INSERT OR IGNORE INTO equipped (user_id) VALUES (?1)",
                [user_id],
            )
            .map_err(|e| (ActionError::NotFound, Some(DbError::from(e))))?;
        self.conn
            .execute(
                &format!("UPDATE equipped SET {col} = ?2 WHERE user_id = ?1"),
                params![user_id, item_id],
            )
            .map_err(|e| (ActionError::NotFound, Some(DbError::from(e))))?;
        self.equipped(user_id)
            .map_err(|e| (ActionError::NotFound, Some(e)))
    }

    pub fn full_progress(
        &self,
        user_id: i64,
        day_kst: &str,
        economy: &Economy,
    ) -> Result<Option<FullProgress>> {
        let Some(prog) = self.progress(user_id)? else {
            return Ok(None);
        };
        let stage = economy.rank_stage(prog.rank_stage);
        let bot_games_rewarded_today: i64 = self
            .conn
            .query_row(
                "SELECT games_rewarded FROM bot_gold_daily WHERE user_id = ?1 AND day_kst = ?2",
                params![user_id, day_kst],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or(0);

        let mut daily_missions = Vec::with_capacity(economy.config.daily_missions.items.len());
        for def in &economy.config.daily_missions.items {
            let (count, claimed): (i64, i64) = self
                .conn
                .query_row(
                    "SELECT count, claimed FROM daily_missions WHERE user_id = ?1 AND day_kst = ?2 AND mission_id = ?3",
                    params![user_id, day_kst, def.id],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?
                .unwrap_or((0, 0));
            daily_missions.push(DailyMissionState {
                id: def.id.clone(),
                label: def.label.clone(),
                count,
                target: def.target,
                claimed: claimed != 0,
            });
        }

        let daily_bonus_claimed = self
            .conn
            .query_row(
                "SELECT 1 FROM daily_bonus_claims WHERE user_id = ?1 AND day_kst = ?2",
                params![user_id, day_kst],
                |r| r.get::<_, i64>(0),
            )
            .optional()?
            .is_some();

        let first_win_sticker_claimed = self
            .conn
            .query_row(
                "SELECT 1 FROM daily_first_win_claims WHERE user_id = ?1 AND day_kst = ?2",
                params![user_id, day_kst],
                |r| r.get::<_, i64>(0),
            )
            .optional()?
            .is_some();

        let last_match_json: Option<String> = self
            .conn
            .query_row(
                "SELECT last_match_json FROM progress WHERE user_id = ?1",
                [user_id],
                |r| r.get(0),
            )
            .optional()?
            .flatten();
        let last_match_reward = last_match_json
            .as_deref()
            .and_then(|raw| serde_json::from_str::<LastMatchReward>(raw).ok());

        let unlocked_set = self.unlocked_apostles(user_id)?;
        let mut unlocked_apostles: Vec<String> = unlocked_set.iter().cloned().collect();
        unlocked_apostles.sort();

        let mut quest_counts = HashMap::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT apostle_id, count FROM apostle_quest_progress WHERE user_id = ?1",
            )?;
            let rows = stmt.query_map([user_id], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
            })?;
            for row in rows {
                let (a, c) = row?;
                quest_counts.insert(a, c);
            }
        }
        let mut quests: Vec<ApostleQuestState> = economy
            .quests
            .values()
            .map(|q| ApostleQuestState {
                apostle: q.apostle.clone(),
                grade: q.grade,
                difficulty: q.difficulty.clone(),
                description: q.description.clone(),
                count: *quest_counts.get(&q.apostle).unwrap_or(&0),
                target: q.target,
                sticker_price: economy.sticker_price_for_apostle(&q.apostle).unwrap_or(0),
                unlocked: unlocked_set.contains(&q.apostle),
            })
            .collect();
        quests.sort_by(|a, b| a.apostle.cmp(&b.apostle));

        let mut ach_state = HashMap::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT achievement_id, count, claimed FROM achievement_progress WHERE user_id = ?1",
            )?;
            let rows = stmt.query_map([user_id], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                ))
            })?;
            for row in rows {
                let (id, count, claimed) = row?;
                ach_state.insert(id, (count, claimed != 0));
            }
        }
        let achievements: Vec<AchievementState> = economy
            .achievements
            .iter()
            .map(|def| {
                let (count, claimed) = ach_state.get(&def.id).copied().unwrap_or((0, false));
                AchievementState {
                    id: def.id.clone(),
                    name: def.name.clone(),
                    meme: def.meme.clone(),
                    description: def.description.clone(),
                    count,
                    target: def.target,
                    reward_gold: def.reward_gold,
                    reward_stickers: def.reward_stickers,
                    unlocked: count >= def.target,
                    claimed,
                }
            })
            .collect();

        let mut inventory: Vec<String> = self.inventory(user_id)?.into_iter().collect();
        inventory.sort();
        let equipped = self.equipped(user_id)?;

        Ok(Some(FullProgress {
            rank_stage: prog.rank_stage,
            rank_name: stage.name.clone(),
            rank_points: prog.rank_points,
            next_promo_points: stage.promo_points,
            gold: prog.gold,
            stickers: prog.stickers,
            day_kst: day_kst.to_string(),
            bot_games_rewarded_today,
            bot_daily_game_cap: economy.config.gold.bot_daily_game_cap,
            first_win_sticker_claimed,
            daily_missions,
            daily_bonus_claimed,
            rank_rules: economy.rank_rules_summary(),
            last_match_reward,
            unlocked_apostles,
            quests,
            achievements,
            inventory,
            equipped,
        }))
    }

    #[cfg(test)]
    pub fn grant_currencies_for_test(&self, user_id: i64, gold: i64, stickers: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE progress SET gold = gold + ?2, stickers = stickers + ?3 WHERE user_id = ?1",
            params![user_id, gold, stickers],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: [u8; 32] = [9; 32];

    #[test]
    fn rank_entry_deltas_apply_by_stage_and_match_length() {
        let eco = Economy::load_default().unwrap();
        let db = Db::open_in_memory(KEY).unwrap();
        let uid = db
            .find_or_create_user("google", "entry-deltas", "tester", 1)
            .unwrap();
        for (stage, place, hanchan, expected) in [
            (0, 2, true, 38),
            (1, 3, false, 0),
            (1, 4, true, -23),
            (2, 1, true, 60),
            (2, 4, false, -20),
            (3, 4, true, -45),
        ] {
            db.conn
                .execute(
                    "UPDATE progress SET rank_stage = ?1, rank_points = 50 WHERE user_id = ?2",
                    params![stage, uid],
                )
                .unwrap();
            let result = db
                .settle_match_progress(uid, &eco, place, hanchan, false, &[], &[], 1)
                .unwrap();
            assert_eq!(result.rank_delta, expected);
            assert_eq!(result.rank_points, 50 + expected);
        }
    }

    #[test]
    fn rank_leader_dan_promotes_and_demotes_without_moving_past_ninth() {
        let eco = Economy::load_default().unwrap();
        let db = Db::open_in_memory(KEY).unwrap();
        let uid = db
            .find_or_create_user("google", "leader", "tester", 1)
            .unwrap();
        let cases = [
            // stage, points, place, has bots, expected stage, expected points
            (5, 470, 1, false, 6, 250),
            (6, 470, 1, true, 6, 470),
            (6, 30, 4, false, 6, 0),
            (6, 0, 4, false, 5, 250),
            (13, 480, 1, false, 14, 250),
            (14, 495, 1, false, 14, 525),
            (14, 5, 4, false, 13, 250),
        ];
        for (stage, points, place, bots, expected_stage, expected_points) in cases {
            db.conn
                .execute(
                    "UPDATE progress SET rank_stage = ?1, rank_points = ?2 WHERE user_id = ?3",
                    params![stage, points, uid],
                )
                .unwrap();
            let result = db
                .settle_match_progress(uid, &eco, place, false, bots, &[], &[], 1)
                .unwrap();
            assert_eq!(
                (result.rank_stage, result.rank_points),
                (expected_stage, expected_points)
            );
        }
    }

    #[test]
    fn rank_promotion_bot_rules_and_bot_gold_cap() {
        let eco = Economy::load_default().unwrap();
        let db = Db::open_in_memory(KEY).unwrap();
        let uid = db
            .find_or_create_user("google", "u1", "손님1", 1000)
            .unwrap();
        let now = 1_796_128_000; // 2026-12-01 KST
        let stage1_start = eco.rank_stage(1).start_points;

        // Stage 0 (사도): bot game counts, 4th place gives 0 delta (no demotion).
        let r0 = db
            .settle_match_progress(uid, &eco, 4, false, true, &[], &[], now)
            .unwrap();
        assert_eq!(r0.rank_delta, 0);
        assert_eq!(r0.rank_stage, 0);
        assert_eq!(r0.gold_gained, 30);
        assert_eq!(r0.stickers_gained, 0);

        // Two first-place bot games at +50pt reach the entry promotion threshold.
        for i in 0..2 {
            let r = db
                .settle_match_progress(uid, &eco, 1, false, true, &[], &[], now)
                .unwrap();
            assert_eq!(r.rank_delta, 50);
            assert_eq!(r.stickers_gained, if i == 0 { 1 } else { 0 });
        }
        let p = db.progress(uid).unwrap().unwrap();
        assert_eq!(p.rank_stage, 1);
        assert_eq!(p.rank_points, stage1_start);
        assert_eq!(p.stickers, 1);

        // Stage 1 (이품사도): bot game does NOT move rank points.
        let r_bot = db
            .settle_match_progress(uid, &eco, 1, false, true, &[], &[], now)
            .unwrap();
        assert_eq!(r_bot.rank_delta, 0);
        assert_eq!(r_bot.rank_points, stage1_start);

        // Human 4-player 4th place (-15 per game) demotes 이품사도 -> 사도 (start 0).
        let demote_games = (stage1_start / 15) + 1;
        let mut r_demote = None;
        for _ in 0..demote_games {
            r_demote = Some(
                db.settle_match_progress(uid, &eco, 4, false, false, &[], &[], now)
                    .unwrap(),
            );
        }
        let r_demote = r_demote.unwrap();
        assert_eq!(r_demote.rank_stage, 0);
        assert_eq!(r_demote.rank_points, 0);

        // Four bot games above counted toward the daily cap.
        for _ in 0..6 {
            let r = db
                .settle_match_progress(uid, &eco, 1, false, true, &[], &[], now)
                .unwrap();
            assert_eq!(r.gold_gained, 100);
        }
        let capped = db
            .settle_match_progress(uid, &eco, 1, false, true, &[], &[], now)
            .unwrap();
        assert_eq!(capped.gold_gained, 0);
    }

    #[test]
    fn daily_missions_quest_unlock_shop_and_cascade_delete() {
        let eco = Economy::load_default().unwrap();
        let db = Db::open_in_memory(KEY).unwrap();
        let uid = db
            .find_or_create_user("kakao", "k1", "손님2", 1000)
            .unwrap();
        let now = 1_796_128_000;
        let day = kst_day_string(now);

        // Complete all 3 daily missions + 네르 quest (target 1).
        let res = db
            .settle_match_progress(
                uid,
                &eco,
                1,
                false,
                true,
                &[("play_game", 1), ("win_hand", 1), ("ability_or_riichi", 1)],
                &[("네르", 1)],
                now,
            )
            .unwrap();
        assert_eq!(res.newly_unlocked, vec!["네르".to_string()]);
        assert_eq!(res.stickers_gained, 1);
        assert!(db.is_apostle_unlocked(uid, &eco, "네르").unwrap());

        // Claim daily missions -> 3 * 30 + 100 gold, 1 sticker.
        let claim = db.claim_daily_missions(uid, &day, &eco).unwrap();
        assert_eq!(claim.missions_claimed, 3);
        assert!(claim.bonus_claimed);
        assert_eq!(claim.gold_gained, 190);
        assert_eq!(claim.stickers_gained, 1);

        // Second claim yields nothing.
        let claim2 = db.claim_daily_missions(uid, &day, &eco).unwrap();
        assert_eq!(claim2.gold_gained, 0);
        assert_eq!(claim2.stickers_gained, 0);

        // Sticker unlock + shop buy + equip.
        db.grant_currencies_for_test(uid, 500, 5).unwrap();
        db.unlock_apostle_with_stickers(uid, &eco, "로니", now)
            .unwrap();
        assert!(db.is_apostle_unlocked(uid, &eco, "로니").unwrap());
        assert_eq!(
            db.unlock_apostle_with_stickers(uid, &eco, "로니", now)
                .unwrap_err()
                .0,
            ActionError::AlreadyOwned
        );

        db.buy_shop_item(uid, &eco, "back_gold_coin", now).unwrap();
        let eq = db
            .equip_item(uid, &eco, CosmeticSlot::TileBack, Some("back_gold_coin"))
            .unwrap();
        assert_eq!(eq.tile_back.as_deref(), Some("back_gold_coin"));

        // Cascade delete wipes every table cleanly.
        db.delete_user(uid).unwrap();
        assert!(db.progress(uid).unwrap().is_none());
        assert!(db.unlocked_apostles(uid).unwrap().is_empty());
        assert!(db.inventory(uid).unwrap().is_empty());
    }
}
