//! Janela compacta: o modo (Treino ou Luta), o tamanho e o lugar de cada um, o fundo e se os efeitos ficam.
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

/// Para que a leitura serve agora.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Repetir um combo no Training Mode: cada aperto é julgado na hora.
    #[default]
    Train,
    /// Durante a luta: só grava. O que saiu e o que quebrou aparecem na revisão, depois dela.
    Fight,
}

impl Mode {
    /// O nome que o app desktop entende.
    pub fn id(self) -> &'static str {
        match self {
            Mode::Train => "train",
            Mode::Fight => "fight",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Mode::Train => "Treino",
            Mode::Fight => "Luta",
        }
    }

    pub fn other(self) -> Mode {
        match self {
            Mode::Train => Mode::Fight,
            Mode::Fight => Mode::Train,
        }
    }

    /// Tamanho da janela compacta, em pixels lógicos.
    pub fn size(self) -> (u32, u32) {
        match self {
            Mode::Train => (560, 110),
            Mode::Fight => (220, 36),
        }
    }
}

/// Canto de cima à esquerda da janela, em pixels da tela.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    pub x: i32,
    pub y: i32,
}

/// A parte de um monitor que a barra de tarefas não ocupa, em pixels da tela, e a escala dele.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Monitor {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale: f64,
}

/// Quanto a janela nova fica acima da borda de baixo, em % da altura: entre as barras de Super.
const BOTTOM_MARGIN: u32 = 4;

impl Monitor {
    fn size_of(&self, mode: Mode) -> (i64, i64) {
        let (w, h) = mode.size();
        let scaled = |v: u32| (f64::from(v) * self.scale).round() as i64;
        (scaled(w), scaled(h))
    }

    /// O ponto mais perto de `at` em que a janela cabe inteira.
    fn inside(&self, at: Place, mode: Mode) -> Place {
        let (w, h) = self.size_of(mode);
        let fit = |v: i32, start: i32, room: u32, size: i64| {
            let (v, start) = (i64::from(v), i64::from(start));
            v.clamp(start, start + (i64::from(room) - size).max(0)) as i32
        };
        Place { x: fit(at.x, self.x, self.width, w), y: fit(at.y, self.y, self.height, h) }
    }

    fn contains(&self, x: i64, y: i64) -> bool {
        let (left, top) = (i64::from(self.x), i64::from(self.y));
        (left..left + i64::from(self.width)).contains(&x) && (top..top + i64::from(self.height)).contains(&y)
    }
}

/// Onde a janela compacta abre. O lugar salvo vale enquanto o meio dela estiver num monitor ligado; senão (ou na
/// primeira vez), ela vai para o pé do monitor `current`, no meio.
pub fn place(saved: Option<Place>, mode: Mode, monitors: &[Monitor], current: usize) -> Option<Place> {
    let home = monitors.get(current).or(monitors.first())?;
    let on = saved.and_then(|at| {
        monitors
            .iter()
            .find(|m| {
                let (w, h) = m.size_of(mode);
                m.contains(i64::from(at.x) + w / 2, i64::from(at.y) + h / 2)
            })
            .map(|m| m.inside(at, mode))
    });
    let (w, h) = home.size_of(mode);
    let start = || {
        let x = i64::from(home.x) + (i64::from(home.width) - w) / 2;
        let y = i64::from(home.y) + i64::from(home.height) - h - i64::from(home.height * BOTTOM_MARGIN / 100);
        home.inside(Place { x: x as i32, y: y as i32 }, mode)
    };
    Some(on.unwrap_or_else(start))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HudPrefs {
    pub mode: Mode,
    /// Opacidade do fundo, em %, de `MIN_OPACITY` a `MAX_OPACITY`.
    pub opacity: u8,
    /// "Desempenho máximo": sem feixe, sem brilho e sem nada que se mova sozinho.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub calm: bool,
    /// As iniciais do lutador no lugar do retrato oficial. Vale para o app todo.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub monogram: bool,
    /// Onde a pessoa deixou a janela em cada modo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub train_at: Option<Place>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fight_at: Option<Place>,
}

impl Default for HudPrefs {
    fn default() -> Self {
        HudPrefs {
            mode: Mode::Train,
            opacity: DEFAULT_OPACITY,
            calm: false,
            monogram: false,
            train_at: None,
            fight_at: None,
        }
    }
}

impl HudPrefs {
    /// A mesma preferência, com a opacidade dentro da faixa permitida.
    pub fn clamped(self) -> Self {
        HudPrefs { opacity: self.opacity.clamp(MIN_OPACITY, MAX_OPACITY), ..self }
    }

    pub fn place(&self, mode: Mode) -> Option<Place> {
        match mode {
            Mode::Train => self.train_at,
            Mode::Fight => self.fight_at,
        }
    }

    pub fn moved(self, mode: Mode, at: Place) -> Self {
        match mode {
            Mode::Train => HudPrefs { train_at: Some(at), ..self },
            Mode::Fight => HudPrefs { fight_at: Some(at), ..self },
        }
    }
}

/// Lê o que foi salvo; valor estragado ou ausente vira o padrão (Treino, fundo quase sólido, com efeitos).
pub fn load_hud(raw: Option<&str>) -> HudPrefs {
    raw.and_then(|r| serde_json::from_str::<HudPrefs>(r).ok()).unwrap_or_default().clamped()
}

pub fn save_hud(prefs: &HudPrefs) -> String {
    serde_json::to_string(&prefs.clamped()).unwrap_or_default()
}
