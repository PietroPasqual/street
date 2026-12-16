use std::collections::HashSet;

use super::types::Dir;

/// Direção em notação numpad (1–9) a partir das direções seguradas.
/// SOCD no padrão de torneio: esquerda+direita = neutro, cima+baixo = cima.
/// Do lado direito da tela, frente é a esquerda.
pub fn numpad(held: &HashSet<Dir>, facing_right: bool) -> u8 {
    let left = held.contains(&Dir::Left);
    let right = held.contains(&Dir::Right);
    let up = held.contains(&Dir::Up);
    let down = held.contains(&Dir::Down) && !up;
    let horizontal: i8 = if left == right {
        0
    } else if right == facing_right {
        1
    } else {
        -1
    };
    let vertical: i8 = if up {
        1
    } else if down {
        -1
    } else {
        0
    };
    (5 + horizontal + vertical * 3) as u8
}
