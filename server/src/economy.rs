//! Tunable economy, rank, daily mission, quest, and shop configuration.
//!
//! Loaded from `data/economy.json` (and `data/apostle_quests.csv` / `data/apostle_grades.csv`)
//! so all numeric values can be adjusted after playtesting without editing code.

use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    sync::OnceLock,
};

pub fn shared() -> &'static Economy {
    static ECO: OnceLock<Economy> = OnceLock::new();
    ECO.get_or_init(|| Economy::load_default().expect("default economy.json must be valid"))
}

const DEFAULT_ECONOMY_JSON: &str = include_str!("../../data/economy.json");
const APOSTLE_QUESTS_CSV: &str = include_str!("../../data/apostle_quests.csv");
const APOSTLE_GRADES_CSV: &str = include_str!("../../data/apostle_grades.csv");
const ACHIEVEMENTS_JSON: &str = include_str!("../../data/achievements.json");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RankStage {
    pub id: i64,
    pub name: String,
    pub promo_points: Option<i64>,
    pub start_points: i64,
    pub bot_allowed: bool,
    pub demote_allowed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deltas_tonpu: Option<[i64; 4]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deltas_hanchan: Option<[i64; 4]>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RankRulesSummary {
    pub stages: Vec<RankStage>,
    pub deltas_tonpu: [i64; 4],
    pub deltas_hanchan: [i64; 4],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoldConfig {
    pub by_rank: [i64; 4],
    pub bot_daily_game_cap: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyMissionDef {
    pub id: String,
    pub label: String,
    pub target: i64,
}

fn default_first_win_stickers() -> i64 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyMissionsConfig {
    pub per_mission_gold: i64,
    pub all_clear_gold: i64,
    pub all_clear_stickers: i64,
    #[serde(default = "default_first_win_stickers")]
    pub first_place_daily_stickers: i64,
    pub items: Vec<DailyMissionDef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Currency {
    Gold,
    Stickers,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CosmeticSlot {
    TileBack,
    TableMat,
    Title,
}

impl CosmeticSlot {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TileBack => "tile_back",
            Self::TableMat => "table_mat",
            Self::Title => "title",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShopItem {
    pub id: String,
    pub slot: CosmeticSlot,
    pub name: String,
    pub currency: Currency,
    pub price: i64,
    pub value: String,
}

fn default_hanchan_deltas() -> [i64; 4] {
    [45, 15, -15, -45]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EconomyConfig {
    pub ranks: Vec<RankStage>,
    pub rank_deltas: [i64; 4],
    #[serde(default = "default_hanchan_deltas")]
    pub rank_deltas_hanchan: [i64; 4],
    pub gold: GoldConfig,
    pub daily_missions: DailyMissionsConfig,
    pub apostle_unlock_stickers: HashMap<String, i64>,
    pub shop: Vec<ShopItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApostleQuestDef {
    pub apostle: String,
    pub grade: u8,
    pub difficulty: String,
    pub condition: String,
    pub target: i64,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AchievementDef {
    pub id: String,
    pub name: String,
    pub meme: String,
    pub description: String,
    pub target: i64,
    pub reward_gold: i64,
    pub reward_stickers: i64,
}

#[derive(Debug, Clone)]
pub struct Economy {
    pub config: EconomyConfig,
    pub starter_apostles: HashSet<String>,
    pub quests: HashMap<String, ApostleQuestDef>,
    pub shop_by_id: HashMap<String, ShopItem>,
    pub achievements: Vec<AchievementDef>,
    pub achievements_by_id: HashMap<String, AchievementDef>,
}

impl Economy {
    /// Load default embedded config (or override via `TRICKCAL_ECONOMY_PATH` env var).
    pub fn load_default() -> Result<Self, String> {
        let json = match std::env::var("TRICKCAL_ECONOMY_PATH") {
            Ok(path) if !path.trim().is_empty() => std::fs::read_to_string(&path)
                .map_err(|e| format!("failed to read TRICKCAL_ECONOMY_PATH ({path}): {e}"))?,
            _ => DEFAULT_ECONOMY_JSON.to_string(),
        };
        Self::from_sources(&json, APOSTLE_GRADES_CSV, APOSTLE_QUESTS_CSV)
    }

    pub fn from_sources(
        economy_json: &str,
        grades_csv: &str,
        quests_csv: &str,
    ) -> Result<Self, String> {
        let config: EconomyConfig =
            serde_json::from_str(economy_json).map_err(|e| format!("invalid economy.json: {e}"))?;
        validate_config(&config)?;

        let mut starter_apostles = HashSet::new();
        for (i, line) in grades_csv.lines().enumerate() {
            if i == 0 || line.trim().is_empty() {
                continue;
            }
            let cols: Vec<&str> = line.split(',').collect();
            if cols.len() >= 4 && cols[3].trim() == "Y" {
                starter_apostles.insert(cols[0].trim().to_string());
            }
        }

        let mut quests = HashMap::new();
        for (i, line) in quests_csv.lines().enumerate() {
            if i == 0 || line.trim().is_empty() {
                continue;
            }
            let cols: Vec<&str> = line.splitn(7, ',').collect();
            if cols.len() < 7 {
                return Err(format!("invalid quest row {}: {line}", i + 1));
            }
            let apostle = cols[0].trim().to_string();
            let grade: u8 = cols[1]
                .trim()
                .parse()
                .map_err(|e| format!("invalid grade on row {}: {e}", i + 1))?;
            let target: i64 = cols[4]
                .trim()
                .parse()
                .map_err(|e| format!("invalid target on row {}: {e}", i + 1))?;
            quests.insert(
                apostle.clone(),
                ApostleQuestDef {
                    apostle,
                    grade,
                    difficulty: cols[2].trim().to_string(),
                    condition: cols[3].trim().to_string(),
                    target,
                    description: cols[6].trim().to_string(),
                },
            );
        }

        let mut shop_by_id = HashMap::new();
        for item in &config.shop {
            if shop_by_id.insert(item.id.clone(), item.clone()).is_some() {
                return Err(format!("duplicate shop item id: {}", item.id));
            }
        }

        let achievements: Vec<AchievementDef> = serde_json::from_str(ACHIEVEMENTS_JSON)
            .map_err(|e| format!("invalid achievements.json: {e}"))?;
        let mut achievements_by_id = HashMap::new();
        for ach in &achievements {
            if ach.target <= 0 || ach.reward_gold < 0 || ach.reward_stickers < 0 {
                return Err(format!("invalid achievement bounds for {}", ach.id));
            }
            if achievements_by_id
                .insert(ach.id.clone(), ach.clone())
                .is_some()
            {
                return Err(format!("duplicate achievement id: {}", ach.id));
            }
        }

        Ok(Self {
            config,
            starter_apostles,
            quests,
            shop_by_id,
            achievements,
            achievements_by_id,
        })
    }

    /// Parse `economy.json` content using embedded apostle grade/quest CSVs.
    pub fn from_str(economy_json: &str) -> Result<Self, String> {
        Self::from_sources(economy_json, APOSTLE_GRADES_CSV, APOSTLE_QUESTS_CSV)
    }

    pub fn rank_rules_summary(&self) -> RankRulesSummary {
        RankRulesSummary {
            stages: self.config.ranks.clone(),
            deltas_tonpu: self.config.rank_deltas,
            deltas_hanchan: self.config.rank_deltas_hanchan,
        }
    }

    pub fn rank_stage(&self, id: i64) -> &RankStage {
        self.config
            .ranks
            .iter()
            .find(|r| r.id == id)
            .unwrap_or(&self.config.ranks[0])
    }

    pub fn sticker_price_for_apostle(&self, apostle: &str) -> Option<i64> {
        let q = self.quests.get(apostle)?;
        self.config
            .apostle_unlock_stickers
            .get(&q.grade.to_string())
            .copied()
    }

    pub fn is_starter_apostle(&self, apostle: &str) -> bool {
        self.starter_apostles.contains(apostle)
    }
}

fn validate_config(cfg: &EconomyConfig) -> Result<(), String> {
    if cfg.ranks.len() < 2 {
        return Err("ranks must have at least 2 stages".into());
    }
    for (idx, r) in cfg.ranks.iter().enumerate() {
        if r.id != idx as i64 {
            return Err(format!("rank stage id {} does not match index {idx}", r.id));
        }
        for deltas in [r.deltas_tonpu, r.deltas_hanchan].into_iter().flatten() {
            if deltas[0] <= 0 || deltas[3] > 0 || deltas.windows(2).any(|pair| pair[0] < pair[1]) {
                return Err(format!("rank stage {idx} has invalid placement deltas"));
            }
        }
    }
    if cfg.rank_deltas[0] <= 0 || cfg.rank_deltas[3] >= 0 {
        return Err("rank_deltas must reward 1st (>0) and penalize 4th (<0)".into());
    }
    if cfg.rank_deltas_hanchan[0] <= 0 || cfg.rank_deltas_hanchan[3] >= 0 {
        return Err("rank_deltas_hanchan must reward 1st (>0) and penalize 4th (<0)".into());
    }
    if cfg.daily_missions.first_place_daily_stickers < 0 {
        return Err("daily_missions.first_place_daily_stickers must be >= 0".into());
    }
    if cfg.daily_missions.items.is_empty() {
        return Err("daily_missions.items must not be empty".into());
    }
    for item in &cfg.shop {
        if item.price <= 0 {
            return Err(format!("shop item {} has non-positive price", item.id));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_economy_and_quests_load_cleanly() {
        let eco = Economy::load_default().expect("economy loads");
        let names: Vec<&str> = eco.config.ranks.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "사도",
                "이품사도",
                "삼품사도",
                "사제",
                "사제장",
                "교주",
                "교주 一段",
                "교주 二段",
                "교주 三段",
                "교주 四段",
                "교주 五段",
                "교주 六段",
                "교주 七段",
                "교주 八段",
                "교주 九段"
            ]
        );
        assert!(eco.config.ranks[0].bot_allowed);
        assert!(!eco.config.ranks[0].demote_allowed);
        assert!(!eco.config.ranks[1].bot_allowed);
        assert!(eco.config.ranks[1].demote_allowed);
        assert_eq!(eco.starter_apostles.len(), 21);
        assert_eq!(eco.quests.len(), 117);
        assert_eq!(eco.config.daily_missions.items.len(), 3);
        assert!(!eco.config.shop.is_empty());
        for (apostle, q) in &eco.quests {
            assert!(
                eco.sticker_price_for_apostle(apostle).unwrap_or(0) > 0,
                "missing sticker price for {apostle} (grade {})",
                q.grade
            );
        }
        let summary = eco.rank_rules_summary();
        assert_eq!(summary.stages, eco.config.ranks);
        assert_eq!(summary.deltas_tonpu, [30, 10, -10, -30]);
        assert_eq!(summary.deltas_hanchan, [45, 15, -15, -45]);
        assert_eq!(eco.config.daily_missions.first_place_daily_stickers, 1);
        assert_eq!(eco.achievements.len(), 50);
        for (idx, ach) in eco.achievements.iter().enumerate() {
            assert_eq!(ach.id, format!("Q{}", idx + 1));
            assert!((50..=200).contains(&ach.reward_gold));
            assert!((0..=2).contains(&ach.reward_stickers));
        }
    }

    #[test]
    fn validates_hanchan_deltas_and_first_place_stickers() {
        let mut val: serde_json::Value = serde_json::from_str(DEFAULT_ECONOMY_JSON).unwrap();
        val["rank_deltas_hanchan"] = serde_json::json!([0, 15, -15, -45]);
        assert!(Economy::from_str(&val.to_string()).is_err());

        val["rank_deltas_hanchan"] = serde_json::json!([45, 15, -15, 0]);
        assert!(Economy::from_str(&val.to_string()).is_err());

        val["rank_deltas_hanchan"] = serde_json::json!([45, 15, -15, -45]);
        val["daily_missions"]["first_place_daily_stickers"] = serde_json::json!(-1);
        assert!(Economy::from_str(&val.to_string()).is_err());

        // Defaults apply cleanly when optional fields are absent.
        if let Some(obj) = val.as_object_mut() {
            obj.remove("rank_deltas_hanchan");
        }
        if let Some(dm) = val["daily_missions"].as_object_mut() {
            dm.remove("first_place_daily_stickers");
        }
        let parsed = Economy::from_str(&val.to_string()).expect("defaults parse cleanly");
        assert_eq!(parsed.config.rank_deltas_hanchan, [45, 15, -15, -45]);
        assert_eq!(parsed.config.daily_missions.first_place_daily_stickers, 1);
    }
}
