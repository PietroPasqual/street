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

/// Tudo o que o jogador pode apertar no Treino. `Side` troca o lado da tela; `Pause` pausa a leitura.
/// A ordem é a das listas da calibração.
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
    Side,
    Pause,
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
            Control::Side => "side",
            Control::Pause => "pause",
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

    pub fn button(self) -> Option<Button> {
        Button::from_id(self.id())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InputEvent {
    pub t: f64,
    pub control: Control,
    pub down: bool,
}

/// Um momento do histórico: direção numpad naquele instante e botões apertados juntos.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub t: f64,
    pub dir: u8,
    pub press: Vec<Button>,
}
