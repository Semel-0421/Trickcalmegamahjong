//! Ability rows from `data/abilities.csv` (single source for apostle abilities).

use std::sync::OnceLock;

const RAW_CSV: &str = include_str!("../../../data/abilities.csv");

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

/// Whether the player chooses to fire the ability (`Active`) or it fires on its own
/// (`Reactive`) when SP, uses and the condition allow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivationKind {
    Active,
    Reactive,
}

/// One ability row of `data/abilities.csv`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbilityMeta {
    pub apostle: String,
    pub race: String,
    pub personality: String,
    pub effect: String,
    pub kind_label: String,
    pub eldain: bool,
    pub name: String,
    pub trigger: String,
    pub limit: Limit,
    pub kind: AbilityKind,
}

impl AbilityMeta {
    /// Active when the trigger contains `임의` or starts with `내 차례`.
    pub fn activation_kind(&self) -> ActivationKind {
        if self.apostle == "셀리네"
            || self.apostle == "벨라"
            || self.trigger.contains("임의")
            || self.trigger.starts_with("내 차례")
        {
            ActivationKind::Active
        } else {
            ActivationKind::Reactive
        }
    }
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
            effect: fields[7].clone(),
            kind_label: fields[8].clone(),
            eldain,
            name: fields[4].clone(),
            trigger: fields[5].clone(),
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

/// All 139 abilities from `data/abilities.csv`, parsed once.
pub fn all_abilities() -> &'static [AbilityMeta] {
    static ABILITIES: OnceLock<Vec<AbilityMeta>> = OnceLock::new();
    ABILITIES.get_or_init(|| parse_abilities(RAW_CSV).expect("data/abilities.csv is valid"))
}

/// Look up one apostle's ability metadata by apostle name.
pub fn by_name(apostle: &str) -> Option<&'static AbilityMeta> {
    all_abilities().iter().find(|m| m.apostle == apostle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meta_139_and_same_as_before() {
        let all = all_abilities();
        assert_eq!(all.len(), 139);
        let first = &all[0];
        assert_eq!(first.race, "요정");
        assert_eq!(first.apostle, "클로에");
        assert!(first.eldain);
        assert_eq!(first.name, "쁘띠 세바스티안");
        assert_eq!(first.limit, Limit::PerGame(1));
        assert_eq!(first.kind, AbilityKind::Odds);
        assert_eq!(first.personality, "광기");
        assert!(!first.effect.is_empty());
        let stack = all.iter().find(|m| m.name == "이젠 피하지 않아").unwrap();
        assert_eq!(stack.limit, Limit::Stack("잎 수".to_string()));
        assert_eq!(
            by_name("클로에").map(|m| m.name.as_str()),
            Some("쁘띠 세바스티안")
        );
        assert!(by_name("없는사도").is_none());
    }

    #[test]
    fn activation_kind_examples() {
        assert_eq!(
            by_name("라이카").unwrap().activation_kind(),
            ActivationKind::Active
        );
        assert_eq!(
            by_name("레테").unwrap().activation_kind(),
            ActivationKind::Active
        );
        assert_eq!(
            by_name("슈팡").unwrap().activation_kind(),
            ActivationKind::Reactive
        );
        assert_eq!(
            by_name("다야(퓨어샤인)").unwrap().activation_kind(),
            ActivationKind::Reactive
        );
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
}
