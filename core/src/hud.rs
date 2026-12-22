//! Preferências da janela compacta: o formato (cartão ou faixa), quanto o fundo cobre o jogo e se os efeitos ficam.
use serde::{Deserialize, Serialize};

/// Chave do localStorage onde ficam as preferências.
pub const HUD_KEY: &str = "hitconfirm:hud";
/// Atalho global que devolve os cliques à janela quando eles passam para o jogo (o app desktop o reserva).
pub const RELEASE_SHORTCUT: &str = "Ctrl+Shift+H";
pub const MIN_OPACITY: u8 = 75;
pub const MAX_OPACITY: u8 = 100;
/// Quase sólido: dá para ler por cima do jogo e ainda perceber o que se mexe atrás.
pub const DEFAULT_OPACITY: u8 = 92;
pub const OPACITY_STEP: u8 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HudShape {
    /// Placar, passos e histórico.
    #[default]
    Card,
    /// Uma linha só, com contador e passos, para caber acima ou abaixo da barra de vida.
    Strip,
}

impl HudShape {
    /// O nome que o app desktop entende.
    pub fn id(self) -> &'static str {
        match self {
            HudShape::Card => "card",
            HudShape::Strip => "strip",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HudPrefs {
    pub shape: HudShape,
    /// Opacidade do fundo, em %, de `MIN_OPACITY` a `MAX_OPACITY`.
    pub opacity: u8,
    /// "Desempenho máximo": sem feixe, sem brilho e sem nada que se mova sozinho.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub calm: bool,
}

impl Default for HudPrefs {
    fn default() -> Self {
        HudPrefs { shape: HudShape::Card, opacity: DEFAULT_OPACITY, calm: false }
    }
}

impl HudPrefs {
    /// A mesma preferência, com a opacidade dentro da faixa permitida.
    pub fn clamped(self) -> Self {
        HudPrefs { opacity: self.opacity.clamp(MIN_OPACITY, MAX_OPACITY), ..self }
    }
}

/// Lê o que foi salvo; valor estragado ou ausente vira o padrão (cartão, fundo quase sólido, com efeitos).
pub fn load_hud(raw: Option<&str>) -> HudPrefs {
    raw.and_then(|r| serde_json::from_str::<HudPrefs>(r).ok()).unwrap_or_default().clamped()
}

pub fn save_hud(prefs: &HudPrefs) -> String {
    serde_json::to_string(&prefs.clamped()).unwrap_or_default()
}
