use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Button {
    LP,
    MP,
    HP,
    LK,
    MK,
    HK,
}

impl Button {
    pub const ALL: [Button; 6] = [Button::LP, Button::MP, Button::HP, Button::LK, Button::MK, Button::HK];

    pub fn id(self) -> &'static str {
        match self {
            Button::LP => "LP",
            Button::MP => "MP",
            Button::HP => "HP",
            Button::LK => "LK",
            Button::MK => "MK",
            Button::HK => "HK",
        }
    }

    pub fn from_id(s: &str) -> Option<Button> {
        Button::ALL.into_iter().find(|b| b.id() == s)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

/// Tudo o que o jogador pode apertar no Treino. `Parry` e `Impact` são os atalhos do jogo para dois botões juntos;
/// de `Side` em diante são atalhos do app: trocar o lado, pausar, Treino / Luta, esconder a janela compacta,
/// próximo combo e zerar. A ordem é a das listas da calibração.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Control {
    Up,
    Down,
    Left,
    Right,
    LP,
    MP,
    HP,
    LK,
    MK,
    HK,
    Parry,
    Impact,
    Side,
    Pause,
    Mode,
    Hide,
    Next,
    Reset,
    Confirm,
    /// Toca o ritmo do combo antes de tentar.
    Rhythm,
}

impl Control {
    pub fn id(self) -> &'static str {
        match self {
            Control::Up => "up",
            Control::Down => "down",
            Control::Left => "left",
            Control::Right => "right",
            Control::LP => "LP",
            Control::MP => "MP",
            Control::HP => "HP",
            Control::LK => "LK",
            Control::MK => "MK",
            Control::HK => "HK",
            Control::Parry => "parry",
            Control::Impact => "impact",
            Control::Side => "side",
            Control::Pause => "pause",
            Control::Mode => "mode",
            Control::Hide => "hide",
            Control::Next => "next",
            Control::Reset => "reset",
            Control::Confirm => "confirm",
            Control::Rhythm => "rhythm",
        }
    }

    pub fn dir(self) -> Option<Dir> {
        match self {
            Control::Up => Some(Dir::Up),
            Control::Down => Some(Dir::Down),
            Control::Left => Some(Dir::Left),
            Control::Right => Some(Dir::Right),
            _ => None,
        }
    }

    /// Os botões do jogo que ele aperta; vazio nas direções e nos atalhos do app.
    pub fn buttons(self) -> &'static [Button] {
        match self {
            Control::LP => &[Button::LP],
            Control::MP => &[Button::MP],
            Control::HP => &[Button::HP],
            Control::LK => &[Button::LK],
            Control::MK => &[Button::MK],
            Control::HK => &[Button::HK],
            Control::Parry => &[Button::MP, Button::MK],
            Control::Impact => &[Button::HP, Button::HK],
            _ => &[],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InputEvent {
    pub t: f64,
    pub control: Control,
    pub down: bool,
}

/// Um momento do histórico: direção numpad naquele instante e botões apertados juntos.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub t: f64,
    pub dir: u8,
    pub press: Vec<Button>,
    /// Quando cada botão deste aperto foi solto; o que ainda está segurado não aparece.
    pub up: Vec<(Button, f64)>,
}
