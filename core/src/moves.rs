//! A tabela de golpes do SF6 (wiki SuperCombo) e as contas offline em cima dela: o que pune, o que cobre a levantada
//! do rival e o que mudou no último patch. `core/data/sf6/moves.json` sai de `tools/golpes.py`.
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

use serde::Deserialize;

use crate::data::{Character, Combo, all_combos, get_character};
use crate::input::combo::parse_combo_for;
use crate::progress::ControlMode;

/// Uma coluna da tabela, na ordem do arquivo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Field {
    Startup,
    Active,
    Recovery,
    Total,
    Guard,
    Hit,
    Block,
    Cancel,
}

impl Field {
    pub const ALL: [Field; 8] = [
        Field::Startup,
        Field::Active,
        Field::Recovery,
        Field::Total,
        Field::Guard,
        Field::Hit,
        Field::Block,
        Field::Cancel,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Field::Startup => "Início",
            Field::Active => "Ativo",
            Field::Recovery => "Recuperação",
            Field::Total => "Total",
            Field::Guard => "Defesa",
            Field::Hit => "No acerto",
            Field::Block => "Na defesa",
            Field::Cancel => "Cancela em",
        }
    }
}

/// Um golpe como a wiki escreve: os valores ficam em texto porque trazem ressalvas ("14(16)", "KD +40").
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "Vec<Cell>")]
pub struct FrameMove {
    pub input: String,
    pub name: String,
    /// O comando no Moderno; vazio se ele não existe lá.
    pub modern: String,
    values: [String; 8],
    /// O que mudou no patch e como era antes.
    pub changed: BTreeMap<Field, String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Cell {
    Text(String),
    Changed(HashMap<String, String>),
}

impl TryFrom<Vec<Cell>> for FrameMove {
    type Error = String;

    fn try_from(row: Vec<Cell>) -> Result<Self, String> {
        let mut texts = Vec::new();
        let mut changed = BTreeMap::new();
        for cell in row {
            match cell {
                Cell::Text(t) => texts.push(t),
                Cell::Changed(old) => {
                    for (at, value) in old {
                        let field = at.parse().ok().and_then(|i: usize| Field::ALL.get(i)).ok_or("coluna estranha")?;
                        changed.insert(*field, value);
                    }
                }
            }
        }
        let mut texts = texts.into_iter();
        let mut next = || texts.next().ok_or("linha curta");
        Ok(FrameMove {
            input: next()?,
            name: next()?,
            modern: next()?,
            values: [next()?, next()?, next()?, next()?, next()?, next()?, next()?, next()?],
            changed,
        })
    }
}

/// O primeiro número do texto, com sinal: "-13(-28)" é -13.
fn lead(text: &str) -> Option<i32> {
    let end = text.char_indices().find(|&(i, c)| !(c.is_ascii_digit() || i == 0 && "+-".contains(c)));
    text[..end.map_or(text.len(), |(i, _)| i)].parse().ok()
}

impl FrameMove {
    pub fn get(&self, field: Field) -> &str {
        &self.values[field as usize]
    }

    /// Em que frame ele encosta: "14+8" soma, "5(9)" é 5. `None` quando a wiki dá um começo que depende de outra coisa.
    pub fn startup(&self) -> Option<u32> {
        let text = self.get(Field::Startup);
        if text.contains("total") || text.contains("(+") {
            return None;
        }
        let first = u32::try_from(lead(text)?).ok()?;
        let rest = &text[first.to_string().len()..];
        let more = rest.strip_prefix('+').and_then(lead).and_then(|n| u32::try_from(n).ok());
        Some(first + more.unwrap_or(0)).filter(|&n| n > 0)
    }

    /// A vantagem de quem bate quando o rival defende.
    pub fn on_block(&self) -> Option<i32> {
        lead(self.get(Field::Block))
    }

    /// Quantos frames sobram antes de o rival levantar, quando o golpe derruba.
    pub fn knockdown(&self) -> Option<u32> {
        let text = self.get(Field::Hit);
        text.strip_prefix('H').unwrap_or(text).strip_prefix("KD ").and_then(lead).and_then(|n| u32::try_from(n).ok())
    }

    /// Quantos frames seguidos ele bate, contando só a primeira vez.
    fn active(&self) -> Option<u32> {
        lead(self.get(Field::Active)).and_then(|n| u32::try_from(n).ok()).filter(|&n| n > 0)
    }

    /// Quanto ele dura quando não acerta nada: a wiki põe esse valor entre parênteses quando é outro.
    fn whiff_total(&self) -> Option<u32> {
        let text = self.get(Field::Total);
        let own = text.split_once('(').map_or(text, |(_, inside)| inside.trim_end_matches(')'));
        own.parse().ok().filter(|&n| n > 0)
    }

    /// O comando do jeito que a pessoa joga; `None` se o golpe não tem comando no Moderno.
    pub fn command(&self, modern: bool) -> Option<&str> {
        let text = if modern { &self.modern } else { &self.input };
        (!text.is_empty()).then_some(text)
    }

    pub fn is_throw(&self) -> bool {
        self.get(Field::Guard) == "T"
    }

    /// Dois quartos de círculo, carga dupla ou dois giros.
    pub fn is_super(&self) -> bool {
        self.get(Field::Cancel).is_empty()
            && ["236236", "214214", "720", "[4]646", "[2]828"].iter().any(|m| self.input.starts_with(m))
    }

    pub fn is_normal(&self) -> bool {
        matches!(self.input.as_bytes(), [b'1'..=b'6', b'L' | b'M' | b'H', b'P' | b'K'])
    }

    /// Sai do chão, sozinho e na hora: sem ser sequência, golpe segurado, estado especial ou reação ao Drive Impact.
    fn stands_alone(&self) -> bool {
        let held =
            |open: char| self.input.split(open).nth(1).is_some_and(|x| !x.starts_with(|c: char| c.is_ascii_digit()));
        let odd = self.input.contains(['~', '.', '(', ' ']) || held('[') || held('{');
        // sem número no acerto é armadilha ou postura, não um golpe que encosta
        !odd && !self.input.ends_with("HPHK") && !self.get(Field::Guard).is_empty() && !self.get(Field::Hit).is_empty()
    }
}

#[derive(Debug, Deserialize)]
pub struct Fighter {
    /// Quanto dura a corrida curta para a frente.
    pub dash: u32,
    pub moves: Vec<FrameMove>,
}

/// O arquivo inteiro, com o patch que ele descreve.
#[derive(Debug, Deserialize)]
pub struct Frames {
    pub patch: String,
    pub date: String,
    /// O dia em que a wiki foi lida.
    pub checked: String,
    fighters: BTreeMap<String, Fighter>,
}

pub fn frames() -> &'static Frames {
    static TABLE: OnceLock<Frames> = OnceLock::new();
    TABLE.get_or_init(|| serde_json::from_str(include_str!("../data/sf6/moves.json")).expect("moves.json válido"))
}

/// Só o Street Fighter 6 tem a tabela.
pub fn has_frames(game_id: &str) -> bool {
    game_id == "sf6"
}

pub fn fighter(id: &str) -> Option<&'static Fighter> {
    frames().fighters.get(id)
}

pub fn moves_of(id: &str) -> &'static [FrameMove] {
    fighter(id).map_or(&[], |f| &f.moves)
}

/// Tira as repetições: a wiki tem uma linha por versão do mesmo comando.
fn once<'a>(moves: impl Iterator<Item = &'a FrameMove>) -> Vec<&'a FrameMove> {
    let mut out: Vec<&FrameMove> = Vec::new();
    for m in moves {
        if !out.iter().any(|x| x.input == m.input) {
            out.push(m);
        }
    }
    out
}

// ---------- punição ----------

/// Os golpes que o rival pode defender e dizem quanto sobra, para escolher de qual se vingar.
pub fn blockable(id: &str) -> Vec<&'static FrameMove> {
    moves_of(id).iter().filter(|m| !m.is_throw() && m.on_block().is_some()).collect()
}

/// Posturas de contra-ataque: a tabela mostra o golpe que sai delas, mas ele só sai se o rival bater.
const COUNTERS: [(&str, &str); 6] = [
    ("arjun", "22HK"),
    ("ingrid", "22K"),
    ("ingrid", "22KK"),
    ("marisa", "214K"),
    ("marisa", "214KK"),
    ("zangief", "22HK"),
];

/// O que `id` acerta num golpe que ficou `minus` frames negativo na defesa dele: quem começa em até `minus` frames.
/// Do mais lento ao mais rápido. A conta não vê distância.
pub fn punishers(id: &str, minus: u32) -> Vec<&'static FrameMove> {
    let fits = |m: &&FrameMove| {
        m.stands_alone() && m.startup().is_some_and(|s| s <= minus) && !COUNTERS.contains(&(id, m.input.as_str()))
    };
    let mut out = once(moves_of(id).iter().filter(fits));
    out.sort_by_key(|m| std::cmp::Reverse(m.startup()));
    out
}

/// Os combos do app que começam por um golpe que cabe na punição, do que mais dói ao que menos dói.
pub fn punish_combos(fighter: &'static Character, minus: u32, mode: ControlMode) -> Vec<&'static Combo> {
    let fast = punishers(&fighter.id, minus);
    let mut out: Vec<&Combo> = fighter
        .combos
        .iter()
        .filter(|c| {
            // Drive Rush, pulo, Counter Hit ou espera antes do primeiro golpe: não é punição na hora
            parse_combo_for(fighter, &c.input)
                .first()
                .is_some_and(|s| s.verifiable && fast.iter().any(|m| m.input == s.label))
        })
        .collect();
    out.sort_by_key(|c| std::cmp::Reverse(c.damage_for(mode)));
    out
}

// ---------- okizeme ----------

/// O que fazer enquanto o rival está no chão, antes do golpe que o espera levantar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filler {
    Dash,
    /// Um golpe solto no ar, só para gastar o tempo.
    Whiff(&'static FrameMove),
}

impl Filler {
    pub fn label(self) -> String {
        match self {
            Filler::Dash => "Corrida curta".to_owned(),
            Filler::Whiff(m) => format!("{} no vazio", m.input),
        }
    }
}

/// Uma receita: os preenchimentos e o golpe que pega a levantada.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Oki {
    pub fillers: Vec<Filler>,
    pub attack: &'static FrameMove,
    /// Em qual dos frames ativos ele encosta no rival, contando do 1.
    pub at: u32,
    /// A vantagem na defesa, já somando os frames ativos que passaram.
    pub on_block: Option<i32>,
}

/// O rival levanta `advantage` frames depois de você poder agir: que sequências têm um golpe já ativo nesse frame?
/// Da maior para a menor vantagem na defesa; empatou, a mais simples primeiro.
pub fn okis(id: &str, advantage: u32) -> Vec<Oki> {
    let Some(f) = fighter(id) else { return Vec::new() };
    let whiffs = f.moves.iter().filter(|m| m.is_normal()).filter_map(|m| Some((Filler::Whiff(m), m.whiff_total()?)));
    let singles: Vec<(Filler, u32)> = std::iter::once((Filler::Dash, f.dash)).chain(whiffs).collect();
    let mut plans: Vec<(Vec<Filler>, u32)> = vec![(Vec::new(), 0)];
    plans.extend(singles.iter().map(|&(x, n)| (vec![x], n)));
    // duas etapas: só com a corrida na frente, que é o que leva você até o rival
    plans.extend(singles.iter().map(|&(x, n)| (vec![Filler::Dash, x], f.dash + n)));
    let attacks =
        once(f.moves.iter().filter(|m| m.is_normal() && m.stands_alone() && !m.is_throw() && m.active().is_some()));
    let wakes = advantage + 1;
    let mut out = Vec::new();
    for (fillers, spent) in plans {
        out.extend(attacks.iter().filter_map(|&attack| {
            let first = spent + attack.startup()?;
            let at = (wakes + 1).checked_sub(first).filter(|&at| at >= 1 && at <= attack.active().unwrap_or(0))?;
            let on_block = attack.on_block().map(|b| b + at as i32 - 1);
            Some(Oki { fillers: fillers.clone(), attack, at, on_block })
        }));
    }
    out.sort_by_key(|o| (std::cmp::Reverse(o.on_block), o.fillers.len()));
    out
}

/// Os golpes de `id` que derrubam e dizem por quanto tempo.
pub fn knockdowns(id: &str) -> Vec<&'static FrameMove> {
    moves_of(id).iter().filter(|m| m.knockdown().is_some()).collect()
}

// ---------- o que mudou no patch ----------

pub fn changed_moves(id: &str) -> impl Iterator<Item = &'static FrameMove> {
    moves_of(id).iter().filter(|m| !m.changed.is_empty())
}

/// Num combo, só estas mudanças mexem no tempo de um golpe para o outro.
const IN_COMBOS: [Field; 4] = [Field::Startup, Field::Recovery, Field::Hit, Field::Cancel];

/// "2MP: início 7 (era 8)", para cada golpe do combo que mudou de tempo no último patch.
pub fn combo_changes(combo_id: &str) -> &'static [String] {
    static NOTES: OnceLock<HashMap<&'static str, Vec<String>>> = OnceLock::new();
    let notes = NOTES.get_or_init(|| {
        let mut out = HashMap::new();
        for row in all_combos() {
            let Some(fighter) = get_character(&row.character_id) else { continue };
            let changed: Vec<&FrameMove> = changed_moves(&fighter.id).collect();
            if changed.is_empty() {
                continue;
            }
            let notes = changes_in(fighter, &row.combo.input, &changed);
            if !notes.is_empty() {
                out.insert(row.combo.id.as_str(), notes);
            }
        }
        out
    });
    notes.get(combo_id).map_or(&[], Vec::as_slice)
}

fn changes_in(fighter: &Character, input: &str, changed: &[&FrameMove]) -> Vec<String> {
    let steps = parse_combo_for(fighter, input);
    let hit = changed.iter().filter(|m| steps.iter().any(|s| s.label.trim_start_matches("dl.") == m.input));
    hit.filter_map(|m| {
        let what: Vec<String> = IN_COMBOS
            .iter()
            .filter_map(|f| {
                let old = m.changed.get(f)?;
                let show = |t: &str| if t.is_empty() { "nada".to_owned() } else { t.to_owned() };
                Some(format!("{} {} (era {})", f.label().to_lowercase(), show(m.get(*f)), show(old)))
            })
            .collect();
        (!what.is_empty()).then(|| format!("{}: {}", m.input, what.join(", ")))
    })
    .collect()
}

// ---------- quiz ----------

/// Os golpes que servem de pergunta: um comando só, no chão, com um número claro na defesa. Super fica de fora
/// (todos são puníveis).
pub fn quiz_moves(id: &str) -> Vec<&'static FrameMove> {
    let clear = |m: &&FrameMove| {
        let block = m.get(Field::Block);
        m.stands_alone()
            && !m.is_throw()
            && !m.is_super()
            && block.strip_prefix(['+', '-']).unwrap_or(block).parse::<u32>().is_ok()
    };
    once(moves_of(id).iter().filter(clear))
}
