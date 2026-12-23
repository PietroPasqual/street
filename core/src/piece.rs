//! Treinar só um trecho: o golpe que mais quebra e o que vem logo antes dele.
use crate::input::combo::{Link, Loosely, Step};
use crate::input::sim::unsure;

/// Do primeiro ao último passo do trecho, contando do zero.
pub type Piece = (usize, usize);

/// O golpe só existe por causa do anterior: não dá para começar por ele.
fn leans_on_previous(step: &Step) -> bool {
    step.link == Link::Chain || matches!(step.loosely, Some(Loosely::DriveRush | Loosely::Air { airborne: true }))
}

/// O menor trecho que ensina o passo `i`. `None` no primeiro golpe e quando o trecho seria o combo inteiro.
pub fn around(steps: &[Step], i: usize) -> Option<Piece> {
    steps.get(i).filter(|s| s.verifiable)?;
    let first = steps.iter().position(|s| s.verifiable)?;
    let last = steps.iter().rposition(|s| s.verifiable)?;
    let mut start = (first..i).rev().find(|&j| steps[j].verifiable)?;
    while leans_on_previous(&steps[start])
        && let Some(before) = (first..start).rev().find(|&j| steps[j].verifiable)
    {
        start = before;
    }
    ((start, i) != (first, last)).then_some((start, i))
}

/// Todos os trechos do combo, na ordem em que aparecem.
pub fn pieces(steps: &[Step]) -> Vec<Piece> {
    (0..steps.len()).filter_map(|i| around(steps, i)).collect()
}

/// O golpe seguinte pega como pegaria sozinho? Não depois de Drive Rush, Punish Counter, Super, pulo, nem com o rival no ar
/// ou caído: a vantagem muda, e quem treina o trecho pode começar de qualquer um dos dois jeitos.
fn leaves_as_is(step: &Step) -> bool {
    step.loosely.is_none() && step.game.is_some_and(|game| game.free.is_some() && !game.knocks)
}

/// Os passos do trecho, prontos para o juiz: o primeiro passa a abrir o combo.
pub fn cut(steps: &[Step], (start, end): Piece) -> Vec<Step> {
    let mut out: Vec<Step> = steps.get(start..=end).unwrap_or_default().to_vec();
    if let Some(first) = out.first_mut() {
        first.link = Link::Loose;
        first.late_after = None;
    }
    if !steps.iter().take(start).all(leaves_as_is) {
        unsure(&mut out);
    }
    out
}

/// "Passos 2 e 3" ou "Passos 2 a 4".
pub fn label((start, end): Piece) -> String {
    let joint = if end == start + 1 { "e" } else { "a" };
    format!("Passos {} {joint} {}", start + 1, end + 1)
}
