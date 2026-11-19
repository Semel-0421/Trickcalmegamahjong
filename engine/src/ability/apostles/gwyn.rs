use super::super::hooks::Ability;

pub(super) static GWYN: &dyn Ability = &Gwyn;

struct Gwyn;

impl Ability for Gwyn {
    fn name(&self) -> &'static str {
        "극지귀가길"
    }
}
