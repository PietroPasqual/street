use std::collections::HashSet;

use crate::data::{ComboWithCharacter, Resource};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ComboFilter {
    pub character_id: Option<String>,
    pub difficulty: Option<u8>,
    pub resource: Option<Resource>,
    pub only_pending: bool,
}

pub fn filter_combos<'a>(
    combos: &'a [ComboWithCharacter],
    f: &ComboFilter,
    learned: &HashSet<String>,
) -> Vec<&'a ComboWithCharacter> {
    combos
        .iter()
        .filter(|c| {
            f.character_id.as_ref().is_none_or(|id| &c.character_id == id)
                && f.difficulty.is_none_or(|d| c.combo.difficulty == d)
                && f.resource.is_none_or(|r| c.combo.resource == r)
                && (!f.only_pending || !learned.contains(&c.combo.id))
        })
        .collect()
}
