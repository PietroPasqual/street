//! Progresso salvo no localStorage, no mesmo formato JSON da versão anterior do app.
use serde::Serialize;
use serde_json::Value;

use crate::input::device::Device;
use crate::quiz::Level;

pub const PROGRESS_KEY: &str = "sf6guia:progress";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum NotationMode {
    #[default]
    Arrows,
    Numpad,
    /// Os botões do controle ou do teclado no lugar das siglas; as direções seguem em setas.
    Buttons,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ControlMode {
    #[default]
    Classic,
    Modern,
}

impl ControlMode {
    fn is_classic(&self) -> bool {
        *self == ControlMode::Classic
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub learned: Vec<String>,
    pub notation: NotationMode,
    /// O aparelho do modo Botões; `None` até a pessoa escolher.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<Device>,
    #[serde(default, skip_serializing_if = "ControlMode::is_classic")]
    pub control_mode: ControlMode,
    /// Último personagem aberto, para o "Continuar com…" do Início.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_character: Option<String>,
    /// Último combo escolhido no Treino, para abrir nele da próxima vez.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_combo: Option<String>,
    /// Nível escolhido no quiz; recomenda lutadores no Início.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<Level>,
    /// Mains: até [`MAX_FAVORITES`] lutadores que sobem para o topo das listas, na ordem em que foram marcados.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub favorites: Vec<String>,
    /// True quando a pessoa escolheu pular o quiz, para não reabrir toda vez que trocar de jogo.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub quiz_skipped: bool,
    /// Notas livres de matchup/okizeme por lutador.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub notes: std::collections::BTreeMap<String, String>,
}

/// Quantos mains cabem.
pub const MAX_FAVORITES: usize = 3;

fn non_empty(v: Option<&Value>) -> Option<String> {
    v.and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_string)
}

/// Lê o texto salvo; qualquer coisa estranha volta ao padrão, mas um último personagem/combo estragado
/// (ou um nível estragado) só descarta ele mesmo.
pub fn load_progress(raw: Option<&str>) -> Progress {
    let Some(Value::Object(data)) = raw.and_then(|r| serde_json::from_str::<Value>(r).ok()) else {
        return Progress::default();
    };
    let Some(learned) = data
        .get("learned")
        .and_then(Value::as_array)
        .and_then(|a| a.iter().map(|x| x.as_str().map(str::to_string)).collect::<Option<Vec<_>>>())
    else {
        return Progress::default();
    };
    let notation = match data.get("notation").and_then(Value::as_str) {
        Some("arrows") => NotationMode::Arrows,
        Some("numpad") => NotationMode::Numpad,
        Some("buttons") => NotationMode::Buttons,
        _ => NotationMode::default(),
    };
    let control_mode = match data.get("controlMode").and_then(Value::as_str) {
        Some("modern") => ControlMode::Modern,
        _ => ControlMode::Classic,
    };
    let notes = data
        .get("notes")
        .and_then(Value::as_object)
        .map(|obj| {
            obj.iter()
                .filter_map(|(k, v)| v.as_str().filter(|s| !s.is_empty()).map(|s| (k.clone(), s.to_string())))
                .collect()
        })
        .unwrap_or_default();
    Progress {
        learned,
        notation,
        device: data.get("device").and_then(|v| serde_json::from_value(v.clone()).ok()),
        control_mode,
        last_character: non_empty(data.get("lastCharacter")),
        last_combo: non_empty(data.get("lastCombo")),
        level: data.get("level").and_then(|v| serde_json::from_value::<Level>(v.clone()).ok()),
        // lista estragada descarta só ela; ids repetidos ou demais são aparados
        favorites: data
            .get("favorites")
            .and_then(Value::as_array)
            .map(|a| {
                let mut out: Vec<String> = Vec::new();
                for id in a.iter().filter_map(Value::as_str).filter(|s| !s.is_empty()) {
                    if out.len() < MAX_FAVORITES && !out.iter().any(|x| x == id) {
                        out.push(id.to_string());
                    }
                }
                out
            })
            .unwrap_or_default(),
        quiz_skipped: data.get("quizSkipped").and_then(Value::as_bool).unwrap_or(false),
        notes,
    }
}

pub fn save_progress(p: &Progress) -> String {
    serde_json::to_string(p).unwrap_or_default()
}

pub fn toggle_learned(p: &Progress, combo_id: &str) -> Progress {
    let mut next = p.clone();
    if let Some(i) = next.learned.iter().position(|x| x == combo_id) {
        next.learned.remove(i);
    } else {
        next.learned.push(combo_id.to_string());
    }
    next
}

/// Marca ou desmarca um main. Com [`MAX_FAVORITES`] já marcados, um novo não entra (o progresso fica igual).
pub fn toggle_favorite(p: &Progress, id: &str) -> Progress {
    let mut next = p.clone();
    if let Some(i) = next.favorites.iter().position(|x| x == id) {
        next.favorites.remove(i);
    } else if next.favorites.len() < MAX_FAVORITES {
        next.favorites.push(id.to_string());
    }
    next
}

pub fn with_last_character(p: &Progress, id: &str) -> Progress {
    Progress { last_character: Some(id.to_string()), ..p.clone() }
}

pub fn with_last_combo(p: &Progress, id: &str) -> Progress {
    Progress { last_combo: Some(id.to_string()), ..p.clone() }
}

pub fn with_level(p: &Progress, level: Level) -> Progress {
    Progress { level: Some(level), ..p.clone() }
}

/// Progresso de um jogo ao abri-lo: o salvo, ou um novo que já usa a escrita escolhida no jogo de antes. O aparelho é
/// o mesmo em qualquer jogo, então também vale para um salvo que ainda não tinha.
pub fn start_for(raw: Option<&str>, before: &Progress) -> Progress {
    let p = match raw {
        None => Progress { notation: before.notation, ..Progress::default() },
        Some(r) => load_progress(Some(r)),
    };
    Progress { device: p.device.or(before.device), ..p }
}
