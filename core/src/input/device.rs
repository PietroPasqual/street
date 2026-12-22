//! O botão de verdade (do controle ou do teclado) por trás de cada sigla dos combos.
use serde::{Deserialize, Serialize};

use super::bindings::{Binding, Bindings, CONTROLS, binding_label};
use super::layout::Layout;
use super::types::{Button, Control};

/// De que aparelho são os botões mostrados.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Device {
    #[default]
    Xbox,
    Playstation,
    Keyboard,
}

impl Device {
    pub const ALL: [Device; 3] = [Device::Xbox, Device::Playstation, Device::Keyboard];

    pub fn label(self) -> &'static str {
        match self {
            Device::Xbox => "Xbox",
            Device::Playstation => "PS (PlayStation)",
            Device::Keyboard => "Teclado",
        }
    }

    /// O nome da ligação neste aparelho; `None` quando ela é do outro.
    fn name(self, b: &Binding) -> Option<String> {
        if matches!(b, Binding::Key { .. }) != (self == Device::Keyboard) {
            return None;
        }
        let label = binding_label(b);
        // "Controle: X/□": antes da barra o do Xbox, depois o do PlayStation
        let name = label.strip_prefix("Controle: ").unwrap_or(&label);
        Some(match (self, name.split_once('/')) {
            (Device::Xbox, Some((xbox, _))) => xbox.to_owned(),
            (Device::Playstation, Some((_, playstation))) => playstation.to_owned(),
            _ => name.to_owned(),
        })
    }
}

/// Um botão a apertar: o golpe que ele dá no jogo (`HP`, `1`, `SP`) e o nome dele no aparelho (`RB`, `U`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Press {
    pub button: String,
    pub name: String,
}

/// O Moderno de fábrica: (sigla, botão do controle, tecla). A calibração do app é a do Clássico e não vale aqui.
const MODERN: [(&str, u32, Option<&str>); 6] = [
    ("L", 2, Some("KeyU")),
    ("M", 0, Some("KeyJ")),
    ("H", 1, Some("KeyK")),
    ("SP", 3, Some("KeyI")),
    ("Auto", 7, Some("KeyL")),
    ("DI", 4, Some("KeyY")),
];
/// O NEXUS de fábrica, pela imagem oficial da versão 2.04. O jogo não publicou as teclas dele.
const NEXUS: [(&str, u32, Option<&str>); 5] =
    [("L", 2, None), ("M", 3, None), ("H", 1, None), ("SP", 5, None), ("D", 0, None)];

/// O que apertar para uma sigla; mais de um item é tudo junto. `None` quando ela não é um botão (`DR`, `SA1`), quando
/// não há botão conhecido (o NEXUS no teclado) ou quando a pessoa deixou o golpe sem botão neste aparelho.
pub fn presses(
    layout: Layout,
    simplified: bool,
    device: Device,
    bindings: &Bindings,
    token: &str,
) -> Option<Vec<Press>> {
    if simplified {
        let own: &[_] = match layout {
            Layout::Sf6 => &MODERN,
            Layout::Strive => &NEXUS,
            Layout::Tekken => &[],
        };
        let &(_, index, code) = own.iter().find(|m| m.0 == token)?;
        let key = code.map(|code| Binding::Key { code: code.to_owned() });
        let name = [Some(Binding::Pad { index }), key].iter().flatten().find_map(|b| device.name(b))?;
        return Some(vec![Press { button: token.to_owned(), name }]);
    }
    let on = |control: Control| bindings.get(control).iter().find_map(|b| device.name(b));
    // o atalho de dois botões, quando ele existe: no Tekken só depois de calibrado
    let shortcut = match (layout, token) {
        (Layout::Sf6, "DI") => Some(Control::Impact),
        (Layout::Tekken, "1+2") => Some(Control::HP),
        (Layout::Tekken, "3+4") => Some(Control::HK),
        _ => None,
    };
    if let Some(name) = shortcut.and_then(on) {
        return Some(vec![Press { button: token.to_owned(), name }]);
    }
    let buttons: Vec<Button> = match (layout, token) {
        (Layout::Sf6, "P") => vec![Button::LP],
        (Layout::Sf6, "K") => vec![Button::LK],
        (Layout::Sf6, "PP") => vec![Button::LP, Button::MP],
        (Layout::Sf6, "KK") => vec![Button::LK, Button::MK],
        (Layout::Sf6, "PPP") => vec![Button::LP, Button::MP, Button::HP],
        (Layout::Sf6, "KKK") => vec![Button::LK, Button::MK, Button::HK],
        (Layout::Sf6, "DI") => vec![Button::HP, Button::HK],
        _ => token
            .split('+')
            .map(|name| layout.buttons().iter().copied().find(|b| layout.button(*b) == name))
            .collect::<Option<_>>()?,
    };
    buttons
        .into_iter()
        .map(|b| {
            let control = CONTROLS.into_iter().find(|c| c.id() == b.id())?;
            Some(Press { button: layout.button(b).to_owned(), name: on(control)? })
        })
        .collect()
}

/// O que a sigla pede, para quando ela não é um botão só.
pub fn any_of(layout: Layout, token: &str) -> Option<&'static str> {
    if layout != Layout::Sf6 {
        return None;
    }
    Some(match token {
        "P" => "qualquer soco",
        "K" => "qualquer chute",
        "PP" => "dois socos quaisquer",
        "KK" => "dois chutes quaisquer",
        "PPP" => "os três socos",
        "KKK" => "os três chutes",
        "Auto" => "segure a Assistência",
        "DI" => "Drive Impact",
        _ => return None,
    })
}
