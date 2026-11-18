//! Representative apostles. Each file returns typed effects; the round applies them.

mod belita;
mod daya_pureshine;
mod kanna;
mod komi;
mod shupang;

use super::hooks::Ability;

pub(super) fn by_name(name: &str) -> Option<&'static dyn Ability> {
    match name {
        "슈팡" => Some(shupang::SHUPANG),
        "코미" => Some(komi::KOMI),
        "칸나" => Some(kanna::KANNA),
        "다야(퓨어샤인)" => Some(daya_pureshine::DAYA_PURESHINE),
        "벨리타" => Some(belita::BELITA),
        _ => None,
    }
}
