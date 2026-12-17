use std::collections::HashSet;

use crate::data::{Character, ComboWithCharacter, Content, Resource, content_for};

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

/// Lutadores com combos, do mais perto ao mais longe da dificuldade pedida (empate mantém a ordem do elenco).
pub fn featured_for(difficulty: u8, n: usize) -> Vec<&'static Character> {
    featured_in(content_for("sf6"), difficulty, n)
}

/// Como [`featured_for`], no elenco de um jogo.
pub fn featured_in(content: &'static Content, difficulty: u8, n: usize) -> Vec<&'static Character> {
    let mut list: Vec<_> = content.characters().iter().filter(|c| !c.combos.is_empty()).collect();
    list.sort_by_key(|c| c.difficulty.abs_diff(difficulty));
    list.truncate(n);
    list
}
