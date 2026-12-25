//! O diário das lutas: contra quem foi, como acabou e o que a revisão mostrou.
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::input::layout::Layout;

pub const DIARY_KEY: &str = "hitconfirm:diario";
/// Lutas guardadas; passando disso, saem as mais antigas.
pub const KEEP_NOTES: usize = 100;
/// Um id maior que este só pode ser arquivo estragado.
const MAX_ID: usize = 80;

/// O que marcar numa luta: (id, texto).
pub const TAGS: [(&str, &str); 6] = [
    ("nervoso", "Fiquei nervoso"),
    ("pressa", "Apertei com pressa"),
    ("desisti", "Parei no meio do combo"),
    ("punicao", "Perdi a punição"),
    ("drive", "Fiquei sem Drive"),
    ("canto", "Preso no canto"),
];

/// O texto da marca no jogo em uso: cada um tem a sua barra.
pub fn tag_text(layout: Layout, id: &str) -> Option<&'static str> {
    match (id, layout) {
        ("drive", Layout::Tekken) => Some("Fiquei sem Heat"),
        ("drive", Layout::Strive) => Some("Fiquei sem Tensão"),
        ("drive", Layout::Granblue) => Some("Fiquei sem Bravura"),
        ("drive", Layout::Xko) => Some("Fiquei sem barra de Super"),
        ("drive", Layout::Blazblue) => Some("Fiquei sem Heat"),
        _ => TAGS.iter().find(|(own, _)| *own == id).map(|(_, text)| *text),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FightResult {
    Win,
    Loss,
}

impl FightResult {
    pub const BOTH: [FightResult; 2] = [FightResult::Win, FightResult::Loss];

    pub fn label(self) -> &'static str {
        match self {
            FightResult::Win => "Vitória",
            FightResult::Loss => "Derrota",
        }
    }
}

/// Uma luta anotada.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FightNote {
    /// Dias desde 01/01/1970, no fuso do computador.
    pub day: i32,
    /// O id do combo que estava sendo lido.
    pub combo: String,
    /// O id do lutador do rival; vazio se a pessoa não disse.
    #[serde(default)]
    pub opponent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<FightResult>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub attempts: u32,
    pub hits: u32,
    /// O passo que mais quebrou, contando do zero.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worst: Option<usize>,
}

impl FightNote {
    fn cleaned(mut self) -> Option<FightNote> {
        self.tags.retain(|t| TAGS.iter().any(|(id, _)| id == t));
        self.tags.dedup();
        let sane = self.hits <= self.attempts && self.combo.len() <= MAX_ID && self.opponent.len() <= MAX_ID;
        sane.then_some(self)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Diary {
    notes: Vec<FightNote>,
}

impl Diary {
    /// Da mais antiga para a mais nova.
    pub fn notes(&self) -> &[FightNote] {
        &self.notes
    }

    pub fn add(&mut self, note: FightNote) {
        self.notes.push(note);
        self.trim();
    }

    pub fn remove(&mut self, i: usize) {
        if i < self.notes.len() {
            self.notes.remove(i);
        }
    }

    fn trim(&mut self) {
        let old = self.notes.len().saturating_sub(KEEP_NOTES);
        self.notes.drain(..old);
    }
}

/// Lê o texto salvo; a luta com registro estragado sai sozinha.
pub fn load_diary(raw: Option<&str>) -> Diary {
    let data = raw.and_then(|r| serde_json::from_str::<Value>(r).ok());
    let Some(notes) = data.as_ref().and_then(|d| d.get("notes")).and_then(Value::as_array) else {
        return Diary::default();
    };
    let read = |v: &Value| serde_json::from_value::<FightNote>(v.clone()).ok()?.cleaned();
    let mut diary = Diary { notes: notes.iter().filter_map(read).collect() };
    diary.trim();
    diary
}

pub fn save_diary(d: &Diary) -> String {
    serde_json::to_string(d).unwrap_or_default()
}
