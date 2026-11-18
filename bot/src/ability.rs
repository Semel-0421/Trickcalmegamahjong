//! Special-ability (사도 능력) data and the use/keep decision from `docs/design/10_참고분석.md` §3.2.
//!
//! The data comes from `data/abilities.csv`, the single source for apostle abilities.

use std::sync::OnceLock;

const RAW_CSV: &str = include_str!("../../data/abilities.csv");

/// Per-game use limit of an ability.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Limit {
    /// Usable this many times per game.
    PerGame(u8),
    /// Stack-type ability; the text is the stack condition from the CSV.
    Stack(String),
}

/// One value of the `유형` column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbilityKind {
    Bonus,
    Replace,
    Defense,
    Wall,
    Seal,
    Odds,
    Relax,
    Reversal,
    Furiten,
    Sp,
    Special,
    Random,
    Info,
    Disrupt,
    Dora,
    DoubleEdged,
    Release,
    Counter,
    Score,
    Predict,
    Delay,
    Cost,
}

impl AbilityKind {
    /// Maps a `유형` cell to its variant. `None` for unknown values.
    pub fn from_csv(value: &str) -> Option<Self> {
        Some(match value {
            "가산" => Self::Bonus,
            "치환" => Self::Replace,
            "방어" => Self::Defense,
            "패산" => Self::Wall,
            "봉인" => Self::Seal,
            "확률" => Self::Odds,
            "완화" => Self::Relax,
            "역전" => Self::Reversal,
            "후리텐" => Self::Furiten,
            "SP" => Self::Sp,
            "특수" => Self::Special,
            "랜덤" => Self::Random,
            "정보" => Self::Info,
            "교란" => Self::Disrupt,
            "도라" => Self::Dora,
            "양날" => Self::DoubleEdged,
            "해제" => Self::Release,
            "반격" => Self::Counter,
            "점수" => Self::Score,
            "예측" => Self::Predict,
            "지연" => Self::Delay,
            "비용" => Self::Cost,
            _ => return None,
        })
    }
}

/// One ability row of `data/abilities.csv`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbilityMeta {
    pub apostle: String,
    pub race: String,
    /// CSV `성격` column (e.g. 순수, 공명).
    pub personality: String,
    pub eldain: bool,
    pub name: String,
    pub trigger: String,
    pub effect: String,
    pub limit: Limit,
    pub kind: AbilityKind,
}

/// Apostles that pick a play personality in the lobby (`03_종족과설정.md`).
pub fn is_resonance_apostle(name: &str) -> bool {
    matches!(name, "우로스" | "비비(신성)")
}

/// User-facing limit text (matches generated ability doc).
pub fn limit_display(limit: &Limit) -> String {
    match limit {
        Limit::PerGame(n) => n.to_string(),
        Limit::Stack(s) => s.clone(),
    }
}

impl AbilityKind {
    pub fn label_ko(self) -> &'static str {
        match self {
            Self::Bonus => "가산",
            Self::Replace => "치환",
            Self::Defense => "방어",
            Self::Wall => "패산",
            Self::Seal => "봉인",
            Self::Odds => "확률",
            Self::Relax => "완화",
            Self::Reversal => "역전",
            Self::Furiten => "후리텐",
            Self::Sp => "SP",
            Self::Special => "특수",
            Self::Random => "랜덤",
            Self::Info => "정보",
            Self::Disrupt => "교란",
            Self::Dora => "도라",
            Self::DoubleEdged => "양날",
            Self::Release => "해제",
            Self::Counter => "반격",
            Self::Score => "점수",
            Self::Predict => "예측",
            Self::Delay => "지연",
            Self::Cost => "비용",
        }
    }
}

pub fn find_apostle(name: &str) -> Option<&'static AbilityMeta> {
    all_abilities().iter().find(|m| m.apostle == name)
}

/// Parses the whole CSV text (header included). Errors name the bad line.
pub fn parse_abilities(text: &str) -> Result<Vec<AbilityMeta>, String> {
    const HEADER: [&str; 9] = [
        "종족",
        "사도",
        "성격",
        "엘다인",
        "능력명",
        "발동시점",
        "제한",
        "효과",
        "유형",
    ];
    let mut records = parse_records(text).into_iter().enumerate();
    match records.next() {
        Some((_, header)) if header.iter().map(String::as_str).eq(HEADER) => {}
        _ => return Err("abilities.csv header does not match".to_string()),
    }
    let mut out = Vec::new();
    for (index, fields) in records {
        let line = index + 1;
        if fields.len() != 9 {
            return Err(format!(
                "line {line}: expected 9 fields, found {}",
                fields.len()
            ));
        }
        let kind = AbilityKind::from_csv(&fields[8])
            .ok_or_else(|| format!("line {line}: unknown 유형 {:?}", fields[8]))?;
        let limit = match fields[6].parse::<u8>() {
            Ok(n) => Limit::PerGame(n),
            Err(_) => Limit::Stack(fields[6].clone()),
        };
        let eldain = match fields[3].as_str() {
            "Y" => true,
            "N" => false,
            other => {
                return Err(format!(
                    "line {line}: 엘다인 must be Y or N, found {other:?}"
                ));
            }
        };
        out.push(AbilityMeta {
            race: fields[0].clone(),
            apostle: fields[1].clone(),
            personality: fields[2].clone(),
            eldain,
            name: fields[4].clone(),
            trigger: fields[5].clone(),
            effect: fields[7].clone(),
            limit,
            kind,
        });
    }
    Ok(out)
}

/// Quote-aware CSV split into records of fields. Used by `parse_abilities`.
///
/// Handles `""` escapes and newlines inside quoted fields; `\r\n` and `\n` end records.
/// Blank lines are skipped.
pub fn parse_records(text: &str) -> Vec<Vec<String>> {
    let mut records = Vec::new();
    let mut record = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if in_quotes {
            match c {
                '"' if chars.peek() == Some(&'"') => {
                    chars.next();
                    field.push('"');
                }
                '"' => in_quotes = false,
                _ => field.push(c),
            }
            continue;
        }
        match c {
            '"' => in_quotes = true,
            ',' => record.push(std::mem::take(&mut field)),
            '\r' => {}
            '\n' => {
                record.push(std::mem::take(&mut field));
                if !(record.len() == 1 && record[0].is_empty()) {
                    records.push(std::mem::take(&mut record));
                }
                record.clear();
            }
            _ => field.push(c),
        }
    }
    if !field.is_empty() || !record.is_empty() {
        record.push(field);
        records.push(record);
    }
    records
}

/// All 137 abilities from `data/abilities.csv`, parsed once.
pub fn all_abilities() -> &'static [AbilityMeta] {
    static ABILITIES: OnceLock<Vec<AbilityMeta>> = OnceLock::new();
    ABILITIES.get_or_init(|| parse_abilities(RAW_CSV).expect("data/abilities.csv is valid"))
}

/// Situation the caller estimates for one use decision.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AbilityContext {
    /// Points gained by using the ability now, estimated by the caller.
    pub gain_now: f64,
    pub uses_left: u8,
    pub rounds_left: u32,
    /// Points value of one charge kept for later (see `base_gain_default`).
    pub base_gain: f64,
    /// Threat of the most dangerous opponent, 0.0..=1.0.
    pub threat: f32,
    pub shanten: i8,
    pub draws_left: u8,
    /// True when the hand cannot win without this ability (no yaku, or furiten).
    pub cannot_win_without: bool,
}

/// Decides whether to use the ability now, per `docs/design/10_참고분석.md` §3.2.
pub fn should_use(meta: &AbilityMeta, ctx: &AbilityContext) -> bool {
    if ctx.uses_left == 0 {
        return false;
    }
    match meta.kind {
        AbilityKind::Bonus
        | AbilityKind::Replace
        | AbilityKind::Dora
        | AbilityKind::Score
        | AbilityKind::Defense
        | AbilityKind::Counter => {
            if ctx.rounds_left <= 1 {
                return ctx.gain_now > 0.0;
            }
            let keep = ctx.base_gain * f64::from(ctx.rounds_left) / f64::from(ctx.uses_left);
            ctx.gain_now >= keep
        }
        AbilityKind::Wall | AbilityKind::Odds | AbilityKind::Predict => {
            meta.eldain && ctx.shanten <= 2 && ctx.draws_left >= 6
        }
        AbilityKind::Seal | AbilityKind::Disrupt | AbilityKind::Info | AbilityKind::Delay => {
            ctx.threat >= 0.6
        }
        AbilityKind::Relax | AbilityKind::Furiten | AbilityKind::Release => ctx.cannot_win_without,
        _ => ctx.rounds_left <= 2,
    }
}

/// Placeholder base gain: a quarter of a 13-han child ron (3,932,200 points). Tuned in M8.
pub fn base_gain_default() -> f64 {
    3_932_200.0 * 0.25
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first_of(kind: AbilityKind) -> AbilityMeta {
        all_abilities()
            .iter()
            .find(|m| m.kind == kind)
            .cloned()
            .expect("an ability of this kind exists")
    }

    fn ctx() -> AbilityContext {
        AbilityContext {
            gain_now: 0.0,
            uses_left: 1,
            rounds_left: 8,
            base_gain: 1_000_000.0,
            threat: 0.0,
            shanten: 3,
            draws_left: 0,
            cannot_win_without: false,
        }
    }

    #[test]
    fn parses_137_abilities() {
        let all = all_abilities();
        assert_eq!(all.len(), 137);
        let first = &all[0];
        assert_eq!(first.race, "요정");
        assert_eq!(first.apostle, "클로에");
        assert!(first.eldain);
        assert_eq!(first.personality, "광기");
        assert!(!first.effect.is_empty());
        assert_eq!(first.name, "쁘띠 세바스티안");
        assert_eq!(first.limit, Limit::PerGame(1));
        assert_eq!(first.kind, AbilityKind::Odds);
        assert!(is_resonance_apostle("우로스"));
        assert!(!is_resonance_apostle("클로에"));
        let stack = all.iter().find(|m| m.name == "이젠 피하지 않아").unwrap();
        assert_eq!(stack.limit, Limit::Stack("잎 수".to_string()));
    }

    #[test]
    fn csv_quoted_fields() {
        let records = parse_records("a,\"b,c\",\"d \"\"e\"\"\"\n1,2,3\r\n");
        assert_eq!(records[0], vec!["a", "b,c", "d \"e\""]);
        assert_eq!(records[1], vec!["1", "2", "3"]);
        assert_eq!(records.len(), 2);
    }

    #[test]
    fn all_kind_values_known() {
        let values = [
            "가산",
            "치환",
            "방어",
            "패산",
            "봉인",
            "확률",
            "완화",
            "역전",
            "후리텐",
            "SP",
            "특수",
            "랜덤",
            "정보",
            "교란",
            "도라",
            "양날",
            "해제",
            "반격",
            "점수",
            "예측",
            "지연",
            "비용",
        ];
        for v in values {
            assert!(
                AbilityKind::from_csv(v).is_some(),
                "{v} should map to a kind"
            );
        }
        assert_eq!(AbilityKind::from_csv("없음"), None);
        let text = "종족,사도,성격,엘다인,능력명,발동시점,제한,효과,유형\n\
                    요정,클로에,광기,Y,이름,임의,1,효과,없는유형\n";
        assert!(
            parse_abilities(text).is_err(),
            "unknown 유형 must be a parse error"
        );
    }

    #[test]
    fn bonus_used_when_gain_exceeds_keep_value() {
        let meta = first_of(AbilityKind::Bonus);
        // keep value = 1,000,000 * 4 / 2 = 2,000,000
        let c = AbilityContext {
            gain_now: 3_000_000.0,
            uses_left: 2,
            rounds_left: 4,
            ..ctx()
        };
        assert!(should_use(&meta, &c));
        let c = AbilityContext {
            gain_now: 1_999_999.0,
            ..c
        };
        assert!(!should_use(&meta, &c));
    }

    #[test]
    fn bonus_saved_early_small_gain() {
        let meta = first_of(AbilityKind::Bonus);
        // keep value = 1,000,000 * 8 / 2 = 4,000,000; a 1,000,000 gain is not worth spending now
        let c = AbilityContext {
            gain_now: 1_000_000.0,
            uses_left: 2,
            rounds_left: 8,
            ..ctx()
        };
        assert!(!should_use(&meta, &c));
    }

    #[test]
    fn last_round_uses_any_positive_gain() {
        let meta = first_of(AbilityKind::Bonus);
        let c = AbilityContext {
            gain_now: 1.0,
            uses_left: 2,
            rounds_left: 1,
            ..ctx()
        };
        assert!(should_use(&meta, &c));
        let c = AbilityContext { gain_now: 0.0, ..c };
        assert!(!should_use(&meta, &c));
    }

    #[test]
    fn no_uses_left_never() {
        let c = AbilityContext {
            gain_now: 1e12,
            uses_left: 0,
            rounds_left: 1,
            threat: 1.0,
            cannot_win_without: true,
            ..ctx()
        };
        assert!(!should_use(&first_of(AbilityKind::Bonus), &c));
        assert!(!should_use(&first_of(AbilityKind::Seal), &c));
        assert!(!should_use(&first_of(AbilityKind::Relax), &c));
        assert!(!should_use(&first_of(AbilityKind::Sp), &c));
    }

    #[test]
    fn wall_only_for_eldain_near_tenpai() {
        let eldain_wall = first_of(AbilityKind::Wall);
        assert!(eldain_wall.eldain);
        let mut plain_wall = eldain_wall.clone();
        plain_wall.eldain = false;
        let near = AbilityContext {
            shanten: 2,
            draws_left: 6,
            ..ctx()
        };
        assert!(should_use(&eldain_wall, &near));
        assert!(
            !should_use(&plain_wall, &near),
            "non-엘다인 abilities never use the wall rule"
        );
        assert!(!should_use(
            &eldain_wall,
            &AbilityContext {
                shanten: 3,
                draws_left: 6,
                ..ctx()
            }
        ));
        assert!(!should_use(
            &eldain_wall,
            &AbilityContext {
                shanten: 2,
                draws_left: 5,
                ..ctx()
            }
        ));
    }

    #[test]
    fn seal_on_riichi_threat() {
        let seal = first_of(AbilityKind::Seal);
        assert!(should_use(
            &seal,
            &AbilityContext {
                threat: 0.6,
                ..ctx()
            }
        ));
        assert!(!should_use(
            &seal,
            &AbilityContext {
                threat: 0.59,
                ..ctx()
            }
        ));
    }

    #[test]
    fn relax_when_cannot_win_without() {
        let relax = first_of(AbilityKind::Relax);
        assert!(should_use(
            &relax,
            &AbilityContext {
                cannot_win_without: true,
                ..ctx()
            }
        ));
        assert!(!should_use(
            &relax,
            &AbilityContext {
                cannot_win_without: false,
                gain_now: 1e12,
                ..ctx()
            }
        ));
    }
}
