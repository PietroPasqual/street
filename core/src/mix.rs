//! Combos misturados: sortear entre os que a pessoa já sabe, em vez de repetir um só.
use crate::data::Combo;
use crate::history::History;
use crate::session::Tally;

/// Combos que a mistura precisa ter.
pub const MIN_COMBOS: usize = 2;
/// Acertos seguidos num dia que contam como saber o combo, mesmo sem marcar.
const KNOWN_STREAK: u32 = 10;
/// Erros seguidos antes de passar para outro.
const MAX_MISSES: u32 = 2;

/// Os combos que entram no sorteio.
pub fn known<'a>(combos: &[&'a Combo], learned: impl Fn(&str) -> bool, history: &History) -> Vec<&'a Combo> {
    let dominated = |id: &str| history.practice(id).is_some_and(|p| p.days().iter().any(|d| d.best >= KNOWN_STREAK));
    combos.iter().copied().filter(|c| learned(&c.id) || dominated(&c.id)).collect()
}

/// Sorteia um combo diferente do atual; `roll` vai de 0 a 1, sem chegar em 1.
pub fn draw<'a>(pool: &[&'a Combo], current: &str, roll: f64) -> Option<&'a Combo> {
    let others: Vec<_> = pool.iter().copied().filter(|c| c.id != current).collect();
    let at = (roll.clamp(0.0, 1.0) * others.len() as f64) as usize;
    others.get(at.min(others.len().saturating_sub(1))).copied()
}

/// A conta da mistura, que atravessa os combos.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mix {
    pub tally: Tally,
    misses: u32,
}

impl Mix {
    /// Conta uma tentativa. `true` quando é hora de trocar de combo.
    pub fn count(&mut self, success: bool) -> bool {
        self.tally.count(success);
        self.misses = if success { 0 } else { self.misses + 1 };
        let next = success || self.misses >= MAX_MISSES;
        if next {
            self.misses = 0;
        }
        next
    }
}
