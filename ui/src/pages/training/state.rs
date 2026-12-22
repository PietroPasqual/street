//! O que o Treino conhece antes de qualquer aperto: o que dá para treinar, com que nome, e os combos de cada lutador.
use leptos::prelude::untrack;
use sf6_core::data::{Character, Combo, characters};
use sf6_core::filters::by_difficulty;
use sf6_core::input::bindings::{Binding, Bindings, binding_label};
use sf6_core::input::judge::StepStatus;
use sf6_core::input::types::Control;

use crate::state::AppState;

pub const DRILLS: [(&str, &str, &str); 7] = [
    ("qcf", "Meia-lua para frente (236P)", "236P"),
    ("dp", "Shoryuken / DP (623P)", "623P"),
    ("qcb", "Meia-lua para trás (214K)", "214K"),
    ("charge-bf", "Carga trás → frente ([4]6P)", "[4]6P"),
    ("charge-du", "Carga baixo → cima ([2]8K)", "[2]8K"),
    ("dd", "Baixo, baixo (22P)", "22P"),
    ("spd", "Giro 360° (360P)", "360P"),
];

/// O que se treina.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Combos,
    Drills,
    /// Terminar no acerto e segurar na defesa.
    Confirm,
}

pub fn with_combos() -> impl Iterator<Item = &'static Character> {
    characters().iter().filter(|c| !c.combos.is_empty())
}

pub fn character(id: &str) -> &'static Character {
    with_combos().find(|c| c.id == id).or_else(|| with_combos().next()).expect("há personagens com combos")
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
    let first = character("");
    (first.id.clone(), by_difficulty(&first.combos)[0].id.clone())
}

pub fn control_label(c: Control) -> &'static str {
    match c {
        Control::Up => "Cima",
        Control::Down => "Baixo",
        Control::Left => "Esquerda",
        Control::Right => "Direita",
        Control::Side => "Trocar lado",
        Control::Pause => "Pausar leitura",
        Control::Parry => "Drive Parry (MP+MK)",
        Control::Impact => "Drive Impact (HP+HK)",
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
