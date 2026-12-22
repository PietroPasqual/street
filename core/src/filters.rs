use std::collections::HashSet;

use crate::data::{Character, Combo, ComboWithCharacter, Content, Resource, Situation, content_for};
use crate::mechanics::Mechanic;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ComboFilter {
    pub character_id: Option<String>,
    pub difficulty: Option<u8>,
    pub resource: Option<Resource>,
    pub situation: Option<Situation>,
    pub mechanic: Option<&'static Mechanic>,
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
                && f.situation.is_none_or(|s| c.combo.situation == Some(s))
                && f.mechanic.is_none_or(|m| m.matches(&c.combo))
                && (!f.only_pending || !learned.contains(&c.combo.id))
        })
        .collect()
}

/// Combos do mais fácil ao mais difícil, mantendo a ordem original dentro de cada dificuldade.
pub fn by_difficulty<'a>(combos: impl IntoIterator<Item = &'a Combo>) -> Vec<&'a Combo> {
    let mut list: Vec<&Combo> = combos.into_iter().collect();
    list.sort_by_key(|c| c.difficulty);
    list
}

/// A escada do lutador ([`by_difficulty`]), inteira ou só com os combos de uma situação.
pub fn ladder<'a>(combos: impl IntoIterator<Item = &'a Combo>, situation: Option<Situation>) -> Vec<&'a Combo> {
    let mut list = by_difficulty(combos);
    list.retain(|c| situation.is_none_or(|s| c.situation == Some(s)));
    list
}

/// Vizinhos de um combo numa [`ladder`]: o degrau anterior e o seguinte.
/// Um id que não está na lista não tem vizinhos.
pub fn ladder_neighbors<'a>(ladder: &[&'a Combo], id: &str) -> (Option<&'a Combo>, Option<&'a Combo>) {
    let Some(i) = ladder.iter().position(|c| c.id == id) else { return (None, None) };
    (i.checked_sub(1).map(|p| ladder[p]), ladder.get(i + 1).copied())
}

/// Os mains na frente, na ordem em que foram marcados; o resto do elenco segue na ordem de antes.
pub fn mains_first<'a>(list: impl IntoIterator<Item = &'a Character>, favorites: &[String]) -> Vec<&'a Character> {
    let mut list: Vec<&Character> = list.into_iter().collect();
    list.sort_by_key(|c| favorites.iter().position(|f| f == &c.id).unwrap_or(usize::MAX));
    list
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
