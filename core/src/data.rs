//! Conteúdo do app (personagens, combos, guias), embutido no binário e lido uma vez só.
use std::collections::HashMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::notation::{Notation, TokenKind, tokenize_with};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Resource {
    Nenhum,
    Drive,
    Super,
    /// Barra de Tensão do Strive (Roman Cancel, Overdrive).
    Tension,
    /// Heat: no Tekken 8, uma vez por round (Heat Burst, Heat Smash, Heat Dash); no BlazBlue, a barra que se enche batendo.
    Heat,
    /// Barra Skybound do Granblue (Ultimate Skill, Skybound Art).
    Skybound,
    /// Pontos de Bravura do Granblue (Raging Strike).
    Bravery,
    /// Barras de Super que o combo gasta no 2XKO.
    Bar1,
    Bar2,
    Bar3,
    /// Overdrive do BlazBlue: a barra de Burst inteira.
    Overdrive,
}

impl Resource {
    pub const ALL: [Resource; 11] = [
        Resource::Nenhum,
        Resource::Drive,
        Resource::Super,
        Resource::Tension,
        Resource::Heat,
        Resource::Skybound,
        Resource::Bravery,
        Resource::Bar1,
        Resource::Bar2,
        Resource::Bar3,
        Resource::Overdrive,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Resource::Nenhum => "nenhum",
            Resource::Drive => "drive",
            Resource::Super => "super",
            Resource::Tension => "tension",
            Resource::Heat => "heat",
            Resource::Skybound => "skybound",
            Resource::Bravery => "bravery",
            Resource::Bar1 => "bar1",
            Resource::Bar2 => "bar2",
            Resource::Bar3 => "bar3",
            Resource::Overdrive => "overdrive",
        }
    }

    pub fn from_id(s: &str) -> Option<Resource> {
        Resource::ALL.into_iter().find(|r| r.id() == s)
    }
}

/// Em que momento da luta o combo entra.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Situation {
    Confirmacao,
    Punicao,
    AntiAereo,
    Counter,
    Canto,
    Pulo,
    /// Tekken: perto da parede (o canto dos jogos 3D).
    Parede,
}

impl Situation {
    pub const ALL: [Situation; 7] = [
        Situation::Confirmacao,
        Situation::Punicao,
        Situation::AntiAereo,
        Situation::Counter,
        Situation::Canto,
        Situation::Pulo,
        Situation::Parede,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Situation::Confirmacao => "confirmacao",
            Situation::Punicao => "punicao",
            Situation::AntiAereo => "anti_aereo",
            Situation::Counter => "counter",
            Situation::Canto => "canto",
            Situation::Pulo => "pulo",
            Situation::Parede => "parede",
        }
    }

    pub fn from_id(s: &str) -> Option<Situation> {
        Situation::ALL.into_iter().find(|x| x.id() == s)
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
    /// Versão simplificada do combo (Moderno no SF6, NEXUS no Strive).
    #[serde(default)]
    pub modern_input: Option<String>,
    /// Golpes que o controle simplificado não tem: com eles, o combo só sai no Clássico.
    #[serde(default)]
    pub modern_missing: Vec<String>,
    pub difficulty: u8,
    pub resource: Resource,
    pub damage: Option<u32>,
    /// Dano nos botões do controle simplificado (ver docs/superpowers/specs/2026-12-22-dano-moderno-nexus-design.md).
    #[serde(default)]
    pub modern_damage: Option<u32>,
    pub position: Option<String>,
    pub tip: String,
    pub review: Option<bool>,
    #[serde(default)]
    pub situation: Option<Situation>,
    /// Frase "Quando usar".
    #[serde(default)]
    pub when: Option<String>,
}

impl Combo {
    pub fn input_for(&self, mode: crate::progress::ControlMode) -> &str {
        match mode {
            crate::progress::ControlMode::Modern => self.modern_input.as_deref().unwrap_or(&self.input),
            crate::progress::ControlMode::Classic => &self.input,
        }
    }

    /// Está escrito nos botões do controle simplificado? Sem versão nele, o combo aparece no Clássico.
    pub fn is_modern_in(&self, mode: crate::progress::ControlMode) -> bool {
        mode == crate::progress::ControlMode::Modern && self.modern_input.is_some()
    }

    /// Dano da versão mostrada. Sem número para o controle simplificado, não mostra o do Clássico no lugar.
    pub fn damage_for(&self, mode: crate::progress::ControlMode) -> Option<u32> {
        if self.is_modern_in(mode) { self.modern_damage } else { self.damage }
    }

    /// Por que o combo não tem versão no controle simplificado (`label`: "Moderno", "NEXUS").
    pub fn modern_gap(&self, label: &str) -> Option<String> {
        if self.modern_input.is_some() {
            return None;
        }
        Some(match self.modern_missing.as_slice() {
            [] if crate::own_combos::is_own(&self.id) => {
                format!("Você não escreveu a versão {label}. Os botões acima são do Clássico.")
            }
            [] => format!("Ainda sem versão {label} conferida. Os botões acima são do Clássico."),
            [one] => format!("Só sai no Clássico: o {label} não tem o {one}."),
            [rest @ .., last] => format!("Só sai no Clássico: o {label} não tem o {} nem o {last}.", rest.join(", o ")),
        })
    }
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
    /// Título da lista de teclas; sem ele, "Layout recomendado". O teclado usa o padrão de fábrica do jogo.
    #[serde(default, rename = "layoutTitle")]
    pub layout_title: Option<String>,
    pub layout: Vec<LayoutKey>,
    /// Outras listas de teclas: o controle simplificado e as ações de mais de um botão.
    #[serde(default)]
    pub more: Vec<LayoutGroup>,
    pub settings: Vec<Setting>,
    pub tips: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct LayoutGroup {
    pub title: String,
    pub layout: Vec<LayoutKey>,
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

impl GlossaryItem {
    /// Postura de um lutador do Tekken: só interessa a quem joga com ele.
    pub fn is_stance(&self) -> bool {
        self.meaning.starts_with("Postura ")
    }

    /// Explica um sinal de ligação (`>`, `,`, `~`, `:`), e não uma sigla.
    pub fn is_link(&self) -> bool {
        self.term.starts_with(['>', ',', '~', ':'])
    }
}

/// Uma novidade anunciada do jogo (lutador, temporada ou patch).
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct UpcomingItem {
    pub title: String,
    /// Quando sai (ou saiu), como o anúncio diz.
    pub when: String,
    pub text: String,
}

/// Próximas atualizações do jogo, com a data em que os anúncios foram conferidos.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Upcoming {
    pub checked: String,
    pub items: Vec<UpcomingItem>,
    /// Aviso de que patches podem mudar os combos.
    pub note: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Guides {
    devices: Vec<DeviceGuide>,
    control_types: Vec<ControlType>,
    glossary: Vec<GlossaryItem>,
    upcoming: Upcoming,
}

/// Conteúdo de um jogo: elenco, combos e guias de controle.
pub struct Content {
    characters: Vec<Character>,
    by_id: HashMap<String, usize>,
    combos: Vec<ComboWithCharacter>,
    guides: Guides,
    /// Palavra da notação (`DRC`, `T!`, `dl.`) e o item do glossário que a explica.
    explained: HashMap<String, usize>,
}

impl Content {
    fn parse(characters: &str, guides: &str) -> Content {
        let characters: Vec<Character> = serde_json::from_str(characters).expect("characters.json válido");
        let guides: Guides = serde_json::from_str(guides).expect("devices.json válido");
        let by_id = characters.iter().enumerate().map(|(i, c)| (c.id.clone(), i)).collect();
        let combos = characters
            .iter()
            .flat_map(|c| {
                c.combos.iter().map(|combo| ComboWithCharacter { character_id: c.id.clone(), combo: combo.clone() })
            })
            .collect();
        let explained = explained_words(&guides.glossary);
        Content { characters, by_id, combos, guides, explained }
    }

    pub fn characters(&self) -> &[Character] {
        &self.characters
    }

    pub fn get_character(&self, id: &str) -> Option<&Character> {
        self.by_id.get(id).map(|&i| &self.characters[i])
    }

    pub fn all_combos(&self) -> &[ComboWithCharacter] {
        &self.combos
    }

    pub fn devices(&self) -> &[DeviceGuide] {
        &self.guides.devices
    }

    pub fn control_types(&self) -> &[ControlType] {
        &self.guides.control_types
    }

    pub fn glossary(&self) -> &[GlossaryItem] {
        &self.guides.glossary
    }

    /// O que uma palavra da notação quer dizer, como está no glossário do jogo.
    pub fn explain(&self, word: &str) -> Option<&str> {
        self.explained.get(word).map(|&i| self.guides.glossary[i].meaning.as_str())
    }

    /// Os itens do glossário que explicam as palavras destes comandos, sem repetir, na ordem em que aparecem.
    pub fn explained_in<'a>(
        &self,
        inputs: impl IntoIterator<Item = &'a str>,
        notation: &Notation,
    ) -> Vec<&GlossaryItem> {
        let mut found: Vec<usize> = Vec::new();
        for token in inputs.into_iter().flat_map(|input| tokenize_with(input, notation)) {
            if let Some(&i) = self.explained.get(&token.value)
                && token.kind == TokenKind::Text
                && !found.contains(&i)
            {
                found.push(i);
            }
        }
        found.into_iter().map(|i| &self.guides.glossary[i]).collect()
    }

    pub fn upcoming(&self) -> &Upcoming {
        &self.guides.upcoming
    }
}

/// Os termos do glossário vêm agrupados (`SA1 / SA2 / SA3`, `T! (Tornado)`); cada palavra aponta para o seu item.
/// O que só aparece no meio da explicação (`dl. = atrasar...`) também conta, sem tomar o lugar de um termo.
fn explained_words(glossary: &[GlossaryItem]) -> HashMap<String, usize> {
    let mut words = HashMap::new();
    let mut add = |word: &str, i: usize| {
        if word.chars().any(char::is_alphabetic) {
            words.entry(word.to_owned()).or_insert(i);
        }
    };
    for (i, item) in glossary.iter().enumerate() {
        item.term.split(|c: char| c.is_whitespace() || "/(),".contains(c)).for_each(|w| add(w, i));
    }
    for (i, item) in glossary.iter().enumerate() {
        let parts: Vec<&str> = item.meaning.split_whitespace().collect();
        parts.windows(2).filter(|w| w[1] == "=").for_each(|w| add(w[0], i));
    }
    words
}

/// Conteúdo do jogo pelo id (`"ggst"` é o Strive, `"tekken8"` o Tekken 8, `"gbvsr"` o Granblue, `"2xko"` o 2XKO, `"bbcf"` o BlazBlue; qualquer outro é o Street Fighter 6).
pub fn content_for(game_id: &str) -> &'static Content {
    static SF6: OnceLock<Content> = OnceLock::new();
    static GGST: OnceLock<Content> = OnceLock::new();
    static TEKKEN8: OnceLock<Content> = OnceLock::new();
    static GBVSR: OnceLock<Content> = OnceLock::new();
    static XKO: OnceLock<Content> = OnceLock::new();
    static BBCF: OnceLock<Content> = OnceLock::new();
    match game_id {
        "tekken8" => TEKKEN8.get_or_init(|| {
            Content::parse(
                include_str!("../data/tekken8/characters.json"),
                include_str!("../data/tekken8/devices.json"),
            )
        }),
        "ggst" => GGST.get_or_init(|| {
            Content::parse(include_str!("../data/ggst/characters.json"), include_str!("../data/ggst/devices.json"))
        }),
        "gbvsr" => GBVSR.get_or_init(|| {
            Content::parse(include_str!("../data/gbvsr/characters.json"), include_str!("../data/gbvsr/devices.json"))
        }),
        "2xko" => XKO.get_or_init(|| {
            Content::parse(include_str!("../data/2xko/characters.json"), include_str!("../data/2xko/devices.json"))
        }),
        "bbcf" => BBCF.get_or_init(|| {
            Content::parse(include_str!("../data/bbcf/characters.json"), include_str!("../data/bbcf/devices.json"))
        }),
        _ => SF6.get_or_init(|| {
            Content::parse(include_str!("../data/sf6/characters.json"), include_str!("../data/sf6/devices.json"))
        }),
    }
}

fn content() -> &'static Content {
    content_for("sf6")
}

// Atalhos para o Street Fighter 6 (o Treino e os testes antigos usam estes).
pub fn characters() -> &'static [Character] {
    content().characters()
}

/// O combo e de quem ele é.
pub fn get_combo(id: &str) -> Option<(&'static Character, &'static Combo)> {
    characters().iter().find_map(|c| Some((c, c.combos.iter().find(|x| x.id == id)?)))
}

pub fn get_character(id: &str) -> Option<&'static Character> {
    content().get_character(id)
}

pub fn all_combos() -> &'static [ComboWithCharacter] {
    content().all_combos()
}

pub fn devices() -> &'static [DeviceGuide] {
    content().devices()
}

pub fn control_types() -> &'static [ControlType] {
    content().control_types()
}

pub fn glossary() -> &'static [GlossaryItem] {
    content().glossary()
}

pub fn difficulty_label(d: u8) -> &'static str {
    match d {
        1 => "Fácil",
        2 => "Média",
        _ => "Difícil",
    }
}

pub fn situation_label(s: Situation) -> &'static str {
    match s {
        Situation::Confirmacao => "Confirmação",
        Situation::Punicao => "Punição",
        Situation::AntiAereo => "Anti-aéreo",
        Situation::Counter => "Counter Hit",
        Situation::Canto => "Canto",
        Situation::Pulo => "Pulando",
        Situation::Parede => "Parede",
    }
}

pub fn resource_label(r: Resource) -> &'static str {
    match r {
        Resource::Nenhum => "Sem recurso",
        Resource::Drive => "Barra Drive",
        Resource::Super => "Super Art",
        Resource::Tension => "Tensão",
        Resource::Heat => "Heat",
        Resource::Skybound => "Barra Skybound",
        Resource::Bravery => "Bravura",
        Resource::Bar1 => "1 barra",
        Resource::Bar2 => "2 barras",
        Resource::Bar3 => "3 barras",
        Resource::Overdrive => "Overdrive",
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

/// As iniciais que tomam o lugar do retrato: "Sol Badguy" → "SB", "Ryu" → "RY".
pub fn monogram(name: &str) -> String {
    let mut words = name.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty());
    let first = words.next().unwrap_or_default();
    let start = first.chars().take(1);
    let next: String =
        words.next().map_or_else(|| first.chars().skip(1).take(1).collect(), |w| w.chars().take(1).collect());
    start.chain(next.chars()).flat_map(char::to_uppercase).collect()
}

/// Para a busca: sem acento, sem pontos, espaços e hífens, em minúsculas ("E. Honda" → "ehonda").
pub fn normalize(s: &str) -> String {
    s.chars()
        .map(fold_accent)
        .filter(|c| !matches!(c, '.' | '-') && !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}
