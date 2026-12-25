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
const MODERN: [(&str, u32, Option<&str>); 9] = [
    ("L", 2, Some("KeyU")),
    ("M", 0, Some("KeyJ")),
    ("H", 1, Some("KeyK")),
    ("SP", 3, Some("KeyI")),
    ("Auto", 7, Some("KeyL")),
    ("DI", 4, Some("KeyY")),
    ("DP", 5, Some("KeyO")),
    ("DR", 5, Some("KeyO")),
    ("DRC", 5, Some("KeyO")),
];
/// O NEXUS de fábrica, pela imagem oficial da versão 2.04. O jogo não publicou as teclas dele.
const NEXUS: [(&str, u32, Option<&str>); 6] =
    [("L", 2, None), ("M", 3, None), ("H", 1, None), ("SP", 5, None), ("D", 0, None), ("dash", 4, None)];
/// O Dash do CLASSIC, que a calibração não tem: clique do analógico esquerdo, pela mesma nota oficial, e Q.
const CLASSIC_DASH: (&str, u32, Option<&str>) = ("dash", 10, Some("KeyQ"));
/// O Dash do Granblue, que a calibração também não tem.
const GRANBLUE_DASH: (&str, u32, Option<&str>) = ("dash", 6, Some("KeyL"));

/// E o do 2XKO.
const XKO_DASH: (&str, u32, Option<&str>) = ("dash", 7, Some("Space"));

/// As várias escritas da mesma ação: os Roman Cancels do Strive saem todos igual, e os dashes também.
fn same_action(layout: Layout, token: &str) -> &str {
    match token {
        "RRC" | "YRC" | "PRC" | "BRC" if layout == Layout::Strive => "RC",
        "microdash" | "dc" | "adc" if layout == Layout::Strive => "dash",
        "microdash" if layout == Layout::Granblue => "dash",
        _ => token,
    }
}

/// O que apertar para uma sigla; mais de um item é tudo junto, e nenhum é uma ação só de direção (o `dash` do
/// SF6, em [`motion_after`]). `None` quando ela não é um botão (`jc`, `CH`), quando
/// não há botão conhecido (o NEXUS no teclado) ou quando a pessoa deixou o golpe sem botão neste aparelho.
pub fn presses(
    layout: Layout,
    simplified: bool,
    device: Device,
    bindings: &Bindings,
    token: &str,
) -> Option<Vec<Press>> {
    if layout == Layout::Sf6 && token == "dash" {
        return Some(Vec::new());
    }
    let action = same_action(layout, token);
    let factory = |&(_, index, code): &(&str, u32, Option<&str>), button: &str| {
        let key = code.map(|code| Binding::Key { code: code.to_owned() });
        let name = [Some(Binding::Pad { index }), key].iter().flatten().find_map(|b| device.name(b))?;
        Some(Press { button: button.to_owned(), name })
    };
    if simplified {
        let own: &[_] = match layout {
            Layout::Sf6 => &MODERN,
            Layout::Strive => &NEXUS,
            Layout::Tekken | Layout::Granblue | Layout::Xko | Layout::Blazblue => &[],
        };
        // no NEXUS o Roman Cancel são dois botões
        let parts: &[&str] = if layout == Layout::Strive && action == "RC" { &["L", "M"] } else { &[action] };
        return parts.iter().map(|part| factory(own.iter().find(|m| m.0 == *part)?, part)).collect();
    }
    if action == "dash"
        && let Some(own) = match layout {
            Layout::Strive => Some(&CLASSIC_DASH),
            Layout::Granblue => Some(&GRANBLUE_DASH),
            Layout::Xko => Some(&XKO_DASH),
            _ => None,
        }
    {
        return factory(own, action).map(|press| vec![press]);
    }
    let on = |control: Control| bindings.get(control).iter().find_map(|b| device.name(b));
    // o atalho de vários botões, quando ele existe: fora do SF6, só depois de calibrado
    let shortcut = match (layout, action) {
        (Layout::Sf6, "DI") => Some(Control::Impact),
        (Layout::Sf6, "DP" | "DR" | "DRC") | (Layout::Strive, "RC") => Some(Control::Parry),
        (Layout::Tekken, "HB!") | (Layout::Granblue, "RS" | "RC") => Some(Control::Parry),
        (Layout::Blazblue, "RC") => Some(Control::Parry),
        (Layout::Blazblue, "OD" | "EA") => Some(Control::Impact),
        (Layout::Tekken, "1+2") => Some(Control::HP),
        (Layout::Tekken, "3+4") => Some(Control::HK),
        _ => None,
    };
    if let Some(name) = shortcut.and_then(on) {
        return Some(vec![Press { button: action.to_owned(), name }]);
    }
    let buttons: Vec<Button> = match (layout, action) {
        (Layout::Sf6, "P") => vec![Button::LP],
        (Layout::Sf6, "K") => vec![Button::LK],
        (Layout::Sf6, "PP") => vec![Button::LP, Button::MP],
        (Layout::Sf6, "KK") => vec![Button::LK, Button::MK],
        (Layout::Sf6, "PPP") => vec![Button::LP, Button::MP, Button::HP],
        (Layout::Sf6, "KKK") => vec![Button::LK, Button::MK, Button::HK],
        (Layout::Sf6, "DI") => vec![Button::HP, Button::HK],
        (Layout::Sf6, "DP" | "DR" | "DRC") => vec![Button::MP, Button::MK],
        (Layout::Tekken, "HB!") => vec![Button::MP, Button::LK],
        (Layout::Strive, "RC") => vec![Button::LP, Button::LK, Button::MP],
        (Layout::Granblue, "RS" | "RC") | (Layout::Xko, "Throw") => vec![Button::MP, Button::HP],
        // qualquer botão de ataque serve junto do S1 ou do S2: o app mostra o mais fraco
        (Layout::Xko, "Super1") => vec![Button::LK, Button::LP],
        (Layout::Xko, "Super2") => vec![Button::MK, Button::LP],
        (Layout::Xko, "Ultimate") => vec![Button::LK, Button::MK],
        (Layout::Blazblue, "CT") => vec![Button::LP, Button::MP],
        (Layout::Blazblue, "Throw") => vec![Button::MP, Button::HP],
        (Layout::Blazblue, "RC") => vec![Button::LP, Button::MP, Button::HP],
        (Layout::Blazblue, "OD" | "EA") => vec![Button::LP, Button::MP, Button::HP, Button::LK],
        _ => action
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

/// A direção que completa a ação depois do botão, ou que é a ação inteira: o Drive Rush é o Parry e duas vezes frente.
pub fn motion_after(layout: Layout, token: &str) -> Option<&'static str> {
    (layout == Layout::Sf6 && matches!(token, "DR" | "dash")).then_some("66")
}

/// O que a sigla pede, para quando ela não é um botão só.
pub fn any_of(layout: Layout, token: &str) -> Option<&'static str> {
    Some(match (layout, token) {
        (Layout::Sf6, "P") => "qualquer soco",
        (Layout::Sf6, "K") => "qualquer chute",
        (Layout::Sf6, "PP") => "dois socos quaisquer",
        (Layout::Sf6, "KK") => "dois chutes quaisquer",
        (Layout::Sf6, "PPP") => "os três socos",
        (Layout::Sf6, "KKK") => "os três chutes",
        (Layout::Sf6, "Auto") => "segure a Assistência",
        (Layout::Sf6, "DI") => "Drive Impact",
        (Layout::Sf6, "DP") => "Drive Parry",
        (Layout::Sf6, "DR") => "Drive Rush, com o Drive Parry e duas vezes para frente",
        (Layout::Sf6, "DRC") => "Drive Rush Cancel, com o Drive Parry durante o golpe",
        (Layout::Sf6, "dash") => "duas vezes para frente",
        (Layout::Strive, "RC" | "RRC" | "YRC" | "PRC" | "BRC") => "Roman Cancel",
        (Layout::Tekken, "HB!") => "Heat Burst",
        (Layout::Granblue, "RS") => "Raging Strike",
        (Layout::Granblue, "RC") => "Raging Chain, logo depois do Raging Strike",
        (Layout::Xko, "Super1") => "Super 1: S1 com L, M ou H",
        (Layout::Xko, "Super2") => "Super 2: S2 com L, M ou H",
        (Layout::Xko, "Ultimate") => "Ultimate: S1 e S2 juntos",
        (Layout::Xko, "Throw") => "Agarrão: M e H juntos",
        (Layout::Blazblue, "RC") => "Rapid Cancel: A, B e C juntos",
        (Layout::Blazblue, "CT") => "Crush Trigger: A e B juntos",
        (Layout::Blazblue, "OD") => "Overdrive: os quatro botões",
        (Layout::Blazblue, "EA") => "Exceed Accel: os quatro botões, durante o Overdrive",
        (Layout::Blazblue, "Throw") => "Agarrão: B e C juntos",
        (Layout::Strive | Layout::Granblue | Layout::Xko, "dash") => "botão de Dash",
        (Layout::Strive | Layout::Granblue, "microdash") => "um toque curto no Dash",
        (Layout::Strive, "dc") => "cancele o golpe com o Dash",
        (Layout::Strive, "adc") => "Dash no ar",
        _ => return None,
    })
}
