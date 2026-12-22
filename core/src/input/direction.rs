use std::collections::HashSet;

use super::types::Dir;

/// Chave do localStorage onde fica a regra escolhida.
pub const SOCD_KEY: &str = "hitconfirm:socd";

/// Regra para resolver direções verticais opostas (cima + baixo).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SocdMode {
    /// Padrão SF6 / Capcom Pro Tour: cima + baixo = neutro.
    #[default]
    Neutral,
    /// Hitbox clássico: cima + baixo = cima.
    UpPriority,
}

impl SocdMode {
    pub fn id(self) -> &'static str {
        match self {
            SocdMode::Neutral => "neutral",
            SocdMode::UpPriority => "up",
        }
    }

    /// Lê o que foi salvo; valor ausente ou desconhecido vira o padrão do SF6.
    pub fn load(raw: Option<&str>) -> SocdMode {
        if raw == Some(SocdMode::UpPriority.id()) { SocdMode::UpPriority } else { SocdMode::default() }
    }
}

/// Direção em notação numpad (1–9) a partir das direções seguradas com a regra SOCD escolhida.
/// Esquerda + direita = neutro em ambos os modos. Do lado direito da tela, frente é a esquerda.
pub fn numpad_with_socd(held: &HashSet<Dir>, facing_right: bool, socd: SocdMode) -> u8 {
    let left = held.contains(&Dir::Left);
    let right = held.contains(&Dir::Right);
    let raw_up = held.contains(&Dir::Up);
    let raw_down = held.contains(&Dir::Down);
    let (up, down) = match (raw_up, raw_down, socd) {
        (true, true, SocdMode::Neutral) => (false, false),
        (true, true, SocdMode::UpPriority) => (true, false),
        (u, d, _) => (u, d),
    };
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

/// Direção em notação numpad (1–9) a partir das direções seguradas.
/// Direções opostas seguem a regra padrão do app, a do SF6: as duas juntas = neutro.
/// Do lado direito da tela, frente é a esquerda.
pub fn numpad(held: &HashSet<Dir>, facing_right: bool) -> u8 {
    numpad_with_socd(held, facing_right, SocdMode::default())
}
