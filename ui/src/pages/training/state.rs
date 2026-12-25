//! O que o Treino conhece antes de qualquer aperto: o que dá para treinar, com que nome, e os combos de cada lutador.
use leptos::prelude::untrack;
use sf6_core::data::{Character, Combo, Content};
use sf6_core::filters::by_difficulty;
use sf6_core::input::bindings::{Binding, Bindings, binding_label};
use sf6_core::input::judge::StepStatus;
use sf6_core::input::layout::Layout;
use sf6_core::input::types::Control;

use crate::state::AppState;

/// (id, nome, comando).
pub type Move = (&'static str, &'static str, &'static str);

const SF6_DRILLS: [Move; 7] = [
    ("qcf", "Meia-lua para frente (236P)", "236P"),
    ("dp", "Shoryuken / DP (623P)", "623P"),
    ("qcb", "Meia-lua para trás (214K)", "214K"),
    ("charge-bf", "Carga trás → frente ([4]6P)", "[4]6P"),
    ("charge-du", "Carga baixo → cima ([2]8K)", "[2]8K"),
    ("dd", "Baixo, baixo (22P)", "22P"),
    ("spd", "Giro 360° (360P)", "360P"),
];

const TEKKEN_DRILLS: [Move; 7] = [
    ("cd", "Wind God Fist (f,n,d,df+2)", "f,n,d,df+2"),
    ("ewgf", "Elétrico (EWGF)", "EWGF"),
    ("iws", "Instant while standing (iws2)", "iws2"),
    ("qcf", "Meia-lua para frente (qcf+1)", "qcf+1"),
    ("qcb", "Meia-lua para trás (qcb+2)", "qcb+2"),
    ("fff", "Correndo (f,f,F+3)", "f,f,F+3"),
    ("ff", "Dois toques para frente (f,F+2)", "f,F+2"),
];

const STRIVE_DRILLS: [Move; 8] = [
    ("qcf", "Meia-lua para frente (236P)", "236P"),
    ("qcb", "Meia-lua para trás (214K)", "214K"),
    ("dp", "Shoryuken / DP (623S)", "623S"),
    ("hcf", "Meio giro para frente (41236H)", "41236H"),
    ("super", "Overdrive (632146H)", "632146H"),
    ("charge-bf", "Carga trás → frente ([4]6S)", "[4]6S"),
    ("charge-du", "Carga baixo → cima ([2]8S)", "[2]8S"),
    ("rc", "Roman Cancel (5H > RC)", "5H > RC"),
];

const GRANBLUE_DRILLS: [Move; 8] = [
    ("qcf", "Meia-lua para frente (236H)", "236H"),
    ("qcb", "Meia-lua para trás (214M)", "214M"),
    ("dp", "Shoryuken / DP (623H)", "623H"),
    ("dd", "Baixo, baixo (22L)", "22L"),
    ("super", "Skybound Art (236236H)", "236236H"),
    ("charge-bf", "Carga trás → frente ([4]6H)", "[4]6H"),
    ("triple", "Triple Attack (c.HHH)", "c.HHH"),
    ("rs", "Raging Strike e Raging Chain (RS~RC)", "RS~RC"),
];

const XKO_DRILLS: [Move; 8] = [
    ("special", "Especial com direção (6S1)", "6S1"),
    ("down", "Especial para baixo (2S2)", "2S2"),
    ("super", "Super 1 (S1 + golpe)", "Super1"),
    ("ultimate", "Ultimate (S1 + S2)", "Ultimate"),
    ("hold", "Golpe segurado (5[H])", "5[H]"),
    ("throw", "Agarrão (M + H)", "Throw"),
    ("launch", "Lançar e pular (2H > 9jc > j.H)", "2H > 9jc > j.H"),
    ("sj", "Super pulo (2H > 9sj > j.H)", "2H > 9sj > j.H"),
];

const BLAZBLUE_DRILLS: [Move; 9] = [
    ("qcf", "Meia-lua para frente (236C)", "236C"),
    ("qcb", "Meia-lua para trás (214B)", "214B"),
    ("dp", "Shoryuken / DP (623C)", "623C"),
    ("super", "Distortion Drive (632146D)", "632146D"),
    ("charge-bf", "Carga trás → frente ([4]6A)", "[4]6A"),
    ("rc", "Rapid Cancel (5C > RC)", "5C > RC"),
    ("ct", "Crush Trigger (CT)", "CT"),
    ("od", "Overdrive (OD)", "OD"),
    ("hjc", "Pulo alto (2C > hjc > j.C)", "2C > hjc > j.C"),
];

pub fn drills(layout: Layout) -> &'static [Move] {
    match layout {
        Layout::Sf6 => &SF6_DRILLS,
        Layout::Tekken => &TEKKEN_DRILLS,
        Layout::Strive => &STRIVE_DRILLS,
        Layout::Granblue => &GRANBLUE_DRILLS,
        Layout::Xko => &XKO_DRILLS,
        Layout::Blazblue => &BLAZBLUE_DRILLS,
    }
}

/// O que se treina.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Combos,
    Drills,
    /// Terminar no acerto e segurar na defesa.
    Confirm,
}

pub fn with_combos(content: &'static Content) -> impl Iterator<Item = &'static Character> {
    content.characters().iter().filter(|c| !c.combos.is_empty())
}

pub fn fighter_of(content: &'static Content, id: &str) -> &'static Character {
    let own = with_combos(content).find(|c| c.id == id);
    own.or_else(|| with_combos(content).next()).expect("há personagens com combos")
}

pub fn combo_of(s: AppState, ch: &'static Character, id: &str) -> &'static Combo {
    let found = s.find_combo(id).filter(|(who, _)| who.id == ch.id).map(|(_, combo)| combo);
    found.unwrap_or_else(|| by_difficulty(&ch.combos)[0])
}

/// Lutador e combo onde o Treino abre: o pedido, se existir; senão o primeiro.
pub fn first_combo(s: AppState, id: Option<&str>) -> (String, String) {
    if let Some((fighter, combo)) = id.and_then(|id| untrack(|| s.find_combo(id))) {
        return (fighter.id.clone(), combo.id.clone());
    }
    let first = fighter_of(untrack(|| s.content()), "");
    (first.id.clone(), by_difficulty(&first.combos)[0].id.clone())
}

pub fn control_label(layout: Layout, c: Control) -> &'static str {
    if let Some(own) = layout.control(c) {
        return own;
    }
    match c {
        Control::Up => "Cima",
        Control::Down => "Baixo",
        Control::Left => "Esquerda",
        Control::Right => "Direita",
        Control::Side => "Trocar lado",
        Control::Pause => "Pausar leitura",
        Control::Mode => "Treino / Luta",
        Control::Hide => "Esconder janela compacta",
        Control::Next => "Próximo combo",
        Control::Reset => "Zerar",
        Control::Confirm => "Pegou no jogo",
        Control::Rhythm => "Ouvir o ritmo",
        other => other.id(),
    }
}

pub fn status_text(s: StepStatus) -> &'static str {
    match s {
        StepStatus::Pending => "",
        StepStatus::Ok => "Certo",
        StepStatus::Fail => "Errado",
        StepStatus::Skip => "Não verificado",
    }
}

pub fn shortcut(b: &Bindings, c: Control) -> Option<String> {
    b.get(c).iter().find(|x| matches!(x, Binding::Key { .. })).map(binding_label)
}

/// O nome do botão com a tecla dele, quando há uma: "Zerar (F9)".
pub fn with_key(label: &str, key: Option<String>) -> String {
    key.map_or_else(|| label.to_owned(), |k| format!("{label} ({k})"))
}
