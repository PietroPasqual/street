use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::layout::Layout;
use super::types::{Control, InputEvent};

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Binding {
    Key { code: String },
    Pad { index: u32 },
    Axis { axis: u32, sign: i8 },
}

impl Binding {
    fn valid(&self) -> bool {
        match self {
            Binding::Key { code } => !code.is_empty(),
            Binding::Pad { .. } => true,
            Binding::Axis { sign, .. } => *sign == 1 || *sign == -1,
        }
    }

    /// Teclado ou controle: cada controle guarda uma ligação de cada família.
    fn is_key(&self) -> bool {
        matches!(self, Binding::Key { .. })
    }
}

pub const BINDINGS_KEY: &str = "sf6guia:bindings";
/// Quantos controles a calibração tem.
const COUNT: usize = 20;
pub const CONTROLS: [Control; COUNT] = [
    Control::Up,
    Control::Down,
    Control::Left,
    Control::Right,
    Control::LP,
    Control::MP,
    Control::HP,
    Control::LK,
    Control::MK,
    Control::HK,
    Control::Parry,
    Control::Impact,
    Control::Side,
    Control::Pause,
    Control::Mode,
    Control::Hide,
    Control::Next,
    Control::Reset,
    Control::Confirm,
    Control::Rhythm,
];
/// Os que chegaram depois: quem já tem calibração salva ganha o padrão deles, menos o que já usa em outra coisa.
const ADDED: [Control; 8] = [
    Control::Parry,
    Control::Impact,
    Control::Mode,
    Control::Hide,
    Control::Next,
    Control::Reset,
    Control::Confirm,
    Control::Rhythm,
];
/// Marca, no que é salvo, a tabela de fábrica já conferida com o manual do SF6.
const CHECKED: &str = "checked";
/// Metade do curso: para o que não é alavanca, e para escolher um eixo na calibração.
const HALF: f64 = 0.5;
/// Quanto da inclinação cabe a cada eixo para ele contar (seno de 22,5°): divide o círculo em oito
/// fatias iguais. Olhando cada eixo sozinho, a diagonal ficava com metade do espaço das retas.
const DIAGONAL_SHARE: f64 = 0.3827;

/// A alavanca está inclinada nessa direção? Os eixos 0 a 3 formam duas alavancas, e quanto elas precisam sair do centro
/// é a zona morta que decide: aqui elas já chegam zeroadas enquanto não passam dela (`apply_deadzone`).
fn axis_on(axes: &[f64], axis: usize, sign: i8) -> bool {
    let at = |i: usize| axes.get(i).copied().unwrap_or(0.0);
    let v = at(axis) * f64::from(sign);
    if axis > 3 {
        return v > HALF;
    }
    v > v.hypot(at(axis ^ 1)) * DIAGONAL_SHARE
}

fn index_of(c: Control) -> usize {
    CONTROLS.iter().position(|x| *x == c).unwrap_or(0)
}

/// Ligações por controle. `None` = controle sem nada salvo (a chave não aparece no JSON).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Bindings {
    lists: [Option<Vec<Binding>>; COUNT],
}

impl Bindings {
    pub fn get(&self, c: Control) -> &[Binding] {
        self.lists[index_of(c)].as_deref().unwrap_or(&[])
    }

    fn set(&mut self, c: Control, list: Vec<Binding>) {
        self.lists[index_of(c)] = Some(list);
    }
}

fn key(code: &str) -> Binding {
    Binding::Key { code: code.into() }
}
fn btn(index: u32) -> Binding {
    Binding::Pad { index }
}
fn axis(axis: u32, sign: i8) -> Binding {
    Binding::Axis { axis, sign }
}

/// Teclado no layout do guia do app + gamepad no mapeamento padrão (XInput).
pub fn default_bindings() -> Bindings {
    let mut b = Bindings::default();
    b.set(Control::Up, vec![key("Space"), key("KeyW"), btn(12), axis(1, -1)]);
    b.set(Control::Down, vec![key("KeyS"), btn(13), axis(1, 1)]);
    b.set(Control::Left, vec![key("KeyA"), btn(14), axis(0, -1)]);
    b.set(Control::Right, vec![key("KeyD"), btn(15), axis(0, 1)]);
    b.set(Control::LP, vec![key("KeyU"), btn(2)]);
    b.set(Control::MP, vec![key("KeyI"), btn(3)]);
    b.set(Control::HP, vec![key("KeyO"), btn(5)]);
    b.set(Control::LK, vec![key("KeyJ"), btn(0)]);
    b.set(Control::MK, vec![key("KeyK"), btn(1)]);
    b.set(Control::HK, vec![key("KeyL"), btn(7)]);
    // sem botão de controle: View/Start do controle resetam a posição e abrem o menu no SF6
    b.set(Control::Side, vec![key("F2")]);
    b.set(Control::Pause, vec![key("F4")]);
    // os atalhos de dois botões que o jogo já traz nos ombros e no teclado
    b.set(Control::Parry, vec![key("KeyH"), btn(6)]);
    b.set(Control::Impact, vec![key("KeyY"), btn(4)]);
    // no controle todo botão já faz algo no jogo: estes ficam só no teclado até a pessoa calibrar
    b.set(Control::Mode, vec![key("F6")]);
    b.set(Control::Hide, vec![key("F7")]);
    b.set(Control::Next, vec![key("F8")]);
    b.set(Control::Reset, vec![key("F9")]);
    b.set(Control::Confirm, vec![key("F10")]);
    b.set(Control::Rhythm, vec![key("F3")]);
    b
}

/// As teclas e os botões de fábrica de cada jogo; os atalhos do app são os mesmos em todos.
pub fn default_bindings_for(layout: Layout) -> Bindings {
    let mut b = default_bindings();
    if layout == Layout::Sf6 {
        return b;
    }
    b.set(Control::Up, vec![key("KeyW"), btn(12), axis(1, -1)]);
    let own: [(Control, Vec<Binding>); 8] = match layout {
        Layout::Tekken => [
            (Control::LP, vec![key("KeyU"), btn(2)]),
            (Control::MP, vec![key("KeyI"), btn(3)]),
            (Control::LK, vec![key("KeyJ"), btn(0)]),
            (Control::MK, vec![key("KeyK"), btn(1)]),
            (Control::HP, vec![]),
            (Control::HK, vec![]),
            (Control::Parry, vec![key("KeyP"), btn(5)]),
            // o Ç do teclado brasileiro
            (Control::Impact, vec![key("Semicolon"), btn(7)]),
        ],
        Layout::Granblue => [
            (Control::LP, vec![key("KeyU"), btn(2)]),
            (Control::MP, vec![key("KeyI"), btn(3)]),
            (Control::HP, vec![key("KeyK"), btn(1)]),
            (Control::LK, vec![key("KeyJ"), btn(0)]),
            (Control::MK, vec![key("KeyP"), btn(5)]),
            (Control::HK, vec![key("KeyO"), btn(4)]),
            // o Raging Strike é M+H: o jogo não traz um botão só dele
            (Control::Parry, vec![]),
            (Control::Impact, vec![]),
        ],
        Layout::Xko => [
            (Control::LP, vec![key("KeyJ"), btn(2)]),
            (Control::MP, vec![key("KeyK"), btn(3)]),
            (Control::HP, vec![key("KeyL"), btn(1)]),
            (Control::LK, vec![key("KeyM"), btn(4)]),
            (Control::MK, vec![key("Comma"), btn(5)]),
            (Control::HK, vec![key("Period"), btn(0)]),
            (Control::Parry, vec![key("KeyU"), btn(6)]),
            (Control::Impact, vec![]),
        ],
        Layout::Blazblue => [
            (Control::LP, vec![key("KeyJ"), btn(2)]),
            (Control::MP, vec![key("KeyK"), btn(3)]),
            (Control::HP, vec![key("KeyL"), btn(1)]),
            (Control::LK, vec![key("KeyU"), btn(0)]),
            // o jogo só dá um botão de Rapid Cancel ou de Overdrive a quem configura
            (Control::Parry, vec![]),
            (Control::Impact, vec![]),
            (Control::MK, vec![]),
            (Control::HK, vec![]),
        ],
        _ => [
            (Control::LP, vec![key("KeyJ"), btn(2)]),
            (Control::LK, vec![key("KeyU"), btn(0)]),
            (Control::MP, vec![key("KeyI"), btn(3)]),
            (Control::HP, vec![key("KeyO"), btn(1)]),
            (Control::HK, vec![key("KeyL"), btn(5)]),
            // o jogo não traz um botão de Roman Cancel
            (Control::Parry, vec![]),
            (Control::MK, vec![]),
            (Control::Impact, vec![]),
        ],
    };
    for (control, list) in own {
        b.set(control, list);
    }
    b
}

/// Lê a calibração salva; um controle estragado volta ao padrão sem apagar os demais.
pub fn load_bindings(raw: Option<&str>) -> Bindings {
    load_bindings_for(Layout::Sf6, raw)
}

/// O mesmo, com o padrão do jogo.
pub fn load_bindings_for(layout: Layout, raw: Option<&str>) -> Bindings {
    let defaults = default_bindings_for(layout);
    let Some(Value::Object(data)) = raw.and_then(|r| serde_json::from_str::<Value>(r).ok()) else {
        return defaults;
    };
    let mut out = Bindings::default();
    let mut any_valid = false;
    let mut any_invalid = false;
    for c in CONTROLS {
        let Some(list) = data.get(c.id()) else { continue };
        match serde_json::from_value::<Vec<Binding>>(list.clone()) {
            Ok(list) if list.iter().all(Binding::valid) => {
                out.set(c, list);
                any_valid = true;
            }
            _ => {
                out.set(c, defaults.get(c).to_vec());
                any_invalid = true;
            }
        }
    }
    if any_invalid && !any_valid {
        return defaults;
    }
    // o padrão antigo do SF6 trazia o Parry no LB e o Impact no LT, ao contrário do jogo
    let (parry, impact) = (index_of(Control::Parry), index_of(Control::Impact));
    if layout == Layout::Sf6
        && !data.contains_key(CHECKED)
        && out.get(Control::Parry).contains(&btn(4))
        && out.get(Control::Impact).contains(&btn(6))
    {
        for (i, old, new) in [(parry, 4, 6), (impact, 6, 4)] {
            for binding in out.lists[i].iter_mut().flatten().filter(|b| **b == btn(old)) {
                *binding = btn(new);
            }
        }
    }
    for c in ADDED {
        if out.lists[index_of(c)].is_none() {
            let free: Vec<Binding> = defaults
                .get(c)
                .iter()
                .filter(|&x| !CONTROLS.iter().any(|&other| out.get(other).contains(x)))
                .cloned()
                .collect();
            out.set(c, free);
        }
    }
    out
}

pub fn save_bindings(b: &Bindings) -> String {
    let mut map = Map::new();
    for c in CONTROLS {
        if let Some(list) = &b.lists[index_of(c)] {
            map.insert(c.id().to_string(), serde_json::to_value(list).unwrap_or(Value::Null));
        }
    }
    map.insert(CHECKED.to_owned(), Value::Bool(true));
    Value::Object(map).to_string()
}

/// Troca a ligação de um controle, mantendo as da outra família (teclado x gamepad).
/// A mesma tecla/botão não pode comandar dois controles.
pub fn set_binding(b: &Bindings, control: Control, binding: Binding) -> Bindings {
    let mut next = Bindings::default();
    for c in CONTROLS {
        let i = index_of(c);
        if c == control {
            let mut list = vec![binding.clone()];
            list.extend(b.get(c).iter().filter(|x| x.is_key() != binding.is_key()).cloned());
            next.lists[i] = Some(list);
        } else if let Some(list) = &b.lists[i] {
            next.lists[i] = Some(list.iter().filter(|x| **x != binding).cloned().collect());
        }
    }
    next
}

/// Controles (fora `except`) que já usam esta tecla ou botão: [`set_binding`] tira dela deles.
pub fn binding_owners(b: &Bindings, binding: &Binding, except: Control) -> Vec<Control> {
    CONTROLS.into_iter().filter(|&c| c != except && b.get(c).contains(binding)).collect()
}

pub fn controls_for_key(code: &str, b: &Bindings) -> Vec<Control> {
    CONTROLS
        .into_iter()
        .filter(|c| b.get(*c).iter().any(|x| matches!(x, Binding::Key { code: k } if k == code)))
        .collect()
}

/// Controles acionados pelas teclas seguradas. Duas teclas podem comandar o mesmo controle (W e Espaço):
/// ele só solta quando as duas soltam.
pub fn key_controls<'a>(held: impl IntoIterator<Item = &'a String>, b: &Bindings) -> BTreeSet<Control> {
    held.into_iter().flat_map(|code| controls_for_key(code, b)).collect()
}

pub fn key_codes(b: &Bindings) -> Vec<String> {
    let mut codes: Vec<String> = Vec::new();
    for c in CONTROLS {
        for x in b.get(c) {
            if let Binding::Key { code } = x
                && !codes.contains(code)
            {
                codes.push(code.clone());
            }
        }
    }
    codes
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PadSnapshot {
    pub buttons: Vec<bool>,
    pub axes: Vec<f64>,
}

/// Junta vários controles num só: botão apertado em qualquer um conta. Cada alavanca (eixos 0-1 e 2-3) vem inteira do
/// controle que mais a inclinou: juntar o X de um com o Y do outro daria uma direção que ninguém fez.
pub fn merge_pads(snaps: &[PadSnapshot]) -> Option<PadSnapshot> {
    if snaps.is_empty() {
        return None;
    }
    let nb = snaps.iter().map(|s| s.buttons.len()).max().unwrap_or(0);
    let na = snaps.iter().map(|s| s.axes.len()).max().unwrap_or(0);
    let buttons = (0..nb).map(|i| snaps.iter().any(|s| s.buttons.get(i).copied().unwrap_or(false))).collect();
    let axes = (0..na)
        .map(|i| {
            let at = |s: &PadSnapshot, i: usize| s.axes.get(i).copied().unwrap_or(0.0);
            let tilt = |s: &PadSnapshot| if i > 3 { at(s, i).abs() } else { at(s, i).hypot(at(s, i ^ 1)) };
            let strongest = snaps.iter().fold(&snaps[0], |best, s| if tilt(s) > tilt(best) { s } else { best });
            at(strongest, i)
        })
        .collect();
    Some(PadSnapshot { buttons, axes })
}

pub fn pad_controls(pad: Option<&PadSnapshot>, b: &Bindings) -> BTreeSet<Control> {
    let mut active = BTreeSet::new();
    let Some(pad) = pad else { return active };
    for c in CONTROLS {
        for x in b.get(c) {
            let on = match x {
                Binding::Pad { index } => pad.buttons.get(*index as usize).copied().unwrap_or(false),
                Binding::Axis { axis, sign } => axis_on(&pad.axes, *axis as usize, *sign),
                Binding::Key { .. } => false,
            };
            if on {
                active.insert(c);
            }
        }
    }
    active
}

pub fn diff_controls(prev: &BTreeSet<Control>, next: &BTreeSet<Control>, t: f64) -> Vec<InputEvent> {
    let released = prev.difference(next).map(|&control| InputEvent { t, control, down: false });
    let pressed = next.difference(prev).map(|&control| InputEvent { t, control, down: true });
    released.chain(pressed).collect()
}

fn pad_name(i: u32) -> Option<&'static str> {
    const NAMES: [&str; 16] = [
        "A/✕",
        "B/○",
        "X/□",
        "Y/△",
        "LB/L1",
        "RB/R1",
        "LT/L2",
        "RT/R2",
        "Back/Share",
        "Start/Options",
        "LS/L3",
        "RS/R3",
        "D-pad ↑",
        "D-pad ↓",
        "D-pad ←",
        "D-pad →",
    ];
    NAMES.get(i as usize).copied()
}

fn key_name(code: &str) -> Option<&'static str> {
    Some(match code {
        "Space" => "Espaço",
        "ShiftLeft" => "Shift esq.",
        "ShiftRight" => "Shift dir.",
        "ControlLeft" => "Ctrl esq.",
        "ControlRight" => "Ctrl dir.",
        "AltLeft" => "Alt",
        "AltRight" => "AltGr",
        "Enter" => "Enter",
        "Tab" => "Tab",
        // no teclado brasileiro, o Ç
        "Semicolon" => "Ç / ;",
        "Comma" => ",",
        "Period" => ".",
        "Backspace" => "Backspace",
        "CapsLock" => "Caps Lock",
        "ArrowUp" => "Seta ↑",
        "ArrowDown" => "Seta ↓",
        "ArrowLeft" => "Seta ←",
        "ArrowRight" => "Seta →",
        _ => return None,
    })
}

/// Nome curto para mostrar ao jogador, ex.: "W", "Espaço", "Controle: X/□".
pub fn binding_label(b: &Binding) -> String {
    match b {
        Binding::Key { code } => {
            let one = |prefix: &str| code.strip_prefix(prefix).filter(|t| t.chars().count() == 1);
            if let Some(c) = one("Key").or_else(|| one("Digit")) {
                return c.to_string();
            }
            if let Some(d) = one("Numpad").filter(|t| t.as_bytes()[0].is_ascii_digit()) {
                return format!("Num {d}");
            }
            key_name(code).map_or_else(|| code.clone(), str::to_string)
        }
        Binding::Pad { index } => match pad_name(*index) {
            Some(name) => format!("Controle: {name}"),
            None => format!("Controle: botão {index}"),
        },
        Binding::Axis { axis, sign } if *axis <= 1 => {
            let dir = match (axis, *sign < 0) {
                (0, true) => '←',
                (0, false) => '→',
                (_, true) => '↑',
                (_, false) => '↓',
            };
            format!("Controle: analógico {dir}")
        }
        Binding::Axis { axis, sign } => format!("Controle: eixo {axis}{}", if *sign < 0 { '−' } else { '+' }),
    }
}

/// Na calibração: o botão ou eixo do controle que acabou de ser acionado.
pub fn pad_capture(prev: Option<&PadSnapshot>, next: Option<&PadSnapshot>) -> Option<Binding> {
    let next = next?;
    for (i, pressed) in next.buttons.iter().enumerate() {
        let before = prev.and_then(|p| p.buttons.get(i).copied()).unwrap_or(false);
        if *pressed && !before {
            return Some(Binding::Pad { index: i as u32 });
        }
    }
    for (a, v) in next.axes.iter().enumerate() {
        let before = prev.and_then(|p| p.axes.get(a).copied()).unwrap_or(0.0);
        if v.abs() > HALF && before.abs() <= HALF {
            return Some(Binding::Axis { axis: a as u32, sign: if *v < 0.0 { -1 } else { 1 } });
        }
    }
    None
}

/// Para o monitor da calibração: o que mudou no controle, em palavras. Diz se veio do D-pad ou do
/// analógico, que é o que separa um hitbox em modo analógico de um em modo D-pad.
pub fn describe_pad_change(prev: Option<&PadSnapshot>, next: &PadSnapshot) -> Option<String> {
    for (i, pressed) in next.buttons.iter().enumerate() {
        let before = prev.and_then(|p| p.buttons.get(i).copied()).unwrap_or(false);
        if *pressed && !before {
            return Some(match pad_name(i as u32) {
                Some(name) => format!("botão {i} ({name})"),
                None => format!("botão {i}"),
            });
        }
    }
    for (a, v) in next.axes.iter().enumerate() {
        let sign = if *v < 0.0 { -1 } else { 1 };
        if axis_on(&next.axes, a, sign) && !prev.is_some_and(|p| axis_on(&p.axes, a, sign)) {
            let kind = if a <= 3 { " (analógico)" } else { "" };
            return Some(format!("eixo {a}: {v:+.2}{kind}"));
        }
    }
    None
}
