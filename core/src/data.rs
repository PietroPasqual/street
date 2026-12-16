//! Conteúdo do app (personagens, combos, guias), embutido no binário e lido uma vez só.
use std::collections::HashMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Resource {
    Nenhum,
    Drive,
    Super,
}

impl Resource {
    pub const ALL: [Resource; 3] = [Resource::Nenhum, Resource::Drive, Resource::Super];

    pub fn id(self) -> &'static str {
        match self {
            Resource::Nenhum => "nenhum",
            Resource::Drive => "drive",
            Resource::Super => "super",
        }
    }

    pub fn from_id(s: &str) -> Option<Resource> {
        Resource::ALL.into_iter().find(|r| r.id() == s)
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Move {
    pub name: String,
    pub input: String,
    pub note: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Combo {
    pub id: String,
    pub name: String,
    pub input: String,
    pub difficulty: u8,
    pub resource: Resource,
    pub damage: Option<u32>,
    pub position: Option<String>,
    pub tip: String,
    pub review: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Character {
    pub id: String,
    pub name: String,
    pub archetype: String,
    pub difficulty: u8,
    pub color: String,
    pub patch: String,
    pub release: String,
    pub summary: String,
    pub strengths: Vec<String>,
    pub weaknesses: Vec<String>,
    pub specials: Vec<Move>,
    pub supers: Vec<Move>,
    pub key_moves: Vec<Move>,
    pub game_plan: Vec<String>,
    pub combos: Vec<Combo>,
    pub review: Option<bool>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ComboWithCharacter {
    pub character_id: String,
    pub combo: Combo,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct LayoutKey {
    pub key: String,
    pub action: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Setting {
    pub label: String,
    pub value: String,
    pub why: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct DeviceGuide {
    pub id: String,
    pub name: String,
    pub intro: String,
    pub layout: Vec<LayoutKey>,
    pub settings: Vec<Setting>,
    pub tips: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ControlType {
    pub name: String,
    pub summary: String,
    pub pros: Vec<String>,
    pub cons: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct GlossaryItem {
    pub term: String,
    pub meaning: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Guides {
    devices: Vec<DeviceGuide>,
    control_types: Vec<ControlType>,
    glossary: Vec<GlossaryItem>,
}

struct Content {
    characters: Vec<Character>,
    by_id: HashMap<String, usize>,
    combos: Vec<ComboWithCharacter>,
    guides: Guides,
}

fn content() -> &'static Content {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    CONTENT.get_or_init(|| {
        let characters: Vec<Character> =
            serde_json::from_str(include_str!("../data/characters.json")).expect("characters.json válido");
        let guides: Guides = serde_json::from_str(include_str!("../data/devices.json")).expect("devices.json válido");
        let by_id = characters.iter().enumerate().map(|(i, c)| (c.id.clone(), i)).collect();
        let combos = characters
            .iter()
            .flat_map(|c| {
                c.combos.iter().map(|combo| ComboWithCharacter { character_id: c.id.clone(), combo: combo.clone() })
            })
            .collect();
        Content { characters, by_id, combos, guides }
    })
}

pub fn characters() -> &'static [Character] {
    &content().characters
}

pub fn get_character(id: &str) -> Option<&'static Character> {
    let c = content();
    c.by_id.get(id).map(|&i| &c.characters[i])
}

pub fn all_combos() -> &'static [ComboWithCharacter] {
    &content().combos
}

pub fn devices() -> &'static [DeviceGuide] {
    &content().guides.devices
}

pub fn control_types() -> &'static [ControlType] {
    &content().guides.control_types
}

pub fn glossary() -> &'static [GlossaryItem] {
    &content().guides.glossary
}

pub fn difficulty_label(d: u8) -> &'static str {
    match d {
        1 => "Fácil",
        2 => "Média",
        _ => "Difícil",
    }
}

pub fn resource_label(r: Resource) -> &'static str {
    match r {
        Resource::Nenhum => "Sem recurso",
        Resource::Drive => "Barra Drive",
        Resource::Super => "Super Art",
    }
}

/// Tira acentos dos caracteres latinos usados em português (equivale ao NFD sem marcas, para esse alfabeto).
pub fn fold_accent(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'Á' | 'À' | 'Â' | 'Ã' | 'Ä' | 'Å' => 'A',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'É' | 'È' | 'Ê' | 'Ë' => 'E',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'Í' | 'Ì' | 'Î' | 'Ï' => 'I',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'O',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'Ú' | 'Ù' | 'Û' | 'Ü' => 'U',
        'ç' => 'c',
        'Ç' => 'C',
        'ñ' => 'n',
        'Ñ' => 'N',
        'ý' | 'ÿ' => 'y',
        'Ý' => 'Y',
        _ => c,
    }
}

/// Id legível a partir do nome, ex.: "Confirmação leve" → "confirmacao-leve".
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in s.chars().map(fold_accent).flat_map(char::to_lowercase) {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            if dash && !out.is_empty() {
                out.push('-');
            }
            dash = false;
            out.push(c);
        } else {
            dash = true;
        }
    }
    out
}

/// Para a busca: sem acento, sem pontos, espaços e hífens, em minúsculas ("E. Honda" → "ehonda").
pub fn normalize(s: &str) -> String {
    s.chars()
        .map(fold_accent)
        .filter(|c| !matches!(c, '.' | '-') && !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}
