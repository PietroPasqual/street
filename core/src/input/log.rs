//! Contas do histórico de inputs: intervalo em frames e o rastro de direções antes de cada aperto.
use super::types::Entry;

/// Um frame a 60 FPS (SF6 e Strive rodam travados em 60).
pub const FRAME_MS: f64 = 1000.0 / 60.0;
/// Até onde o rastro olha para trás antes de um aperto: cabe o meio círculo mais lento.
pub const TRAIL_MS: f64 = 600.0;
/// Direções no rastro, no máximo (as mais recentes).
pub const TRAIL_MAX: usize = 8;

/// Milissegundos em frames de 60 FPS, arredondados.
pub fn frames(ms: f64) -> i64 {
    (ms / FRAME_MS).round() as i64
}

/// Direções feitas logo antes do aperto `entries[i]`: desde o aperto anterior e dentro de [`TRAIL_MS`],
/// sem repetir a mesma direção seguida e sem a direção em que o aperto saiu (ela já aparece com o botão).
/// Num 236P sem a diagonal, o rastro mostra `2` em vez de `2 3`: dá para ver o que faltou.
pub fn direction_trail(entries: &[Entry], i: usize) -> Vec<u8> {
    let Some(press) = entries.get(i) else { return Vec::new() };
    let mut dirs: Vec<u8> = entries[..i]
        .iter()
        .rev()
        .take_while(|e| e.press.is_empty() && press.t - e.t <= TRAIL_MS)
        .map(|e| e.dir)
        .collect();
    dirs.reverse();
    dirs.dedup();
    while dirs.last() == Some(&press.dir) {
        dirs.pop();
    }
    let skip = dirs.len().saturating_sub(TRAIL_MAX);
    dirs.split_off(skip)
}
