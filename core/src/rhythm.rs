//! O ritmo de um combo: quantos frames esperar entre um golpe e o seguinte, para ouvir e ver antes de tentar.
use std::collections::HashMap;
use std::sync::OnceLock;

use crate::history::Tempo;
use crate::input::combo::{Link, Loosely, Step};
use crate::input::log::frames;

/// Tempos de um golpe que acerta, em frames desde o aperto: (início, quando ele acaba, melhor hora de cancelar).
/// Vêm da wiki SuperCombo (dezembro de 2026) e já somam a pausa do impacto.
type MoveTime = (u32, u32, u32);

fn table() -> &'static HashMap<String, HashMap<String, MoveTime>> {
    static TABLE: OnceLock<HashMap<String, HashMap<String, MoveTime>>> = OnceLock::new();
    TABLE.get_or_init(|| serde_json::from_str(include_str!("../data/sf6/frames.json")).expect("frames.json válido"))
}

/// "HP" e "5HP" são o mesmo golpe, e o atraso (`dl.`) não muda qual é.
fn name(label: &str) -> String {
    let label = label.trim_start_matches("dl.").trim_start();
    let standing = matches!(label.as_bytes(), [b'L' | b'M' | b'H', b'P' | b'K']);
    if standing { format!("5{label}") } else { label.to_owned() }
}

/// Os tempos do passo `i`: primeiro como parte da sequência em que está, depois como golpe solto.
fn move_time(fighter: &str, steps: &[Step], i: usize) -> Option<MoveTime> {
    let moves = table().get(fighter)?;
    let own = name(&steps[i].label);
    let mut chain = own.clone();
    let mut at = i;
    while at > 0 && steps[at].link == Link::Chain {
        at -= 1;
        if matches!(steps[at].label.as_str(), "DR" | "DRC" | "HJC") {
            break;
        }
        chain = format!("{}~{chain}", name(&steps[at].label));
    }
    moves.get(&chain).or_else(|| moves.get(&own)).copied()
}

/// Quantos frames depois do aperto o golpe encosta.
pub fn startup(fighter: &str, steps: &[Step], i: usize) -> Option<u32> {
    move_time(fighter, steps, i).map(|(startup, ..)| startup)
}

/// Quantos frames depois do aperto o golpe, acertando, acaba.
pub fn over(fighter: &str, steps: &[Step], i: usize) -> Option<u32> {
    move_time(fighter, steps, i).map(|(_, over, _)| over)
}

/// De onde veio o tempo de um golpe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Um acerto que a pessoa viu pegar.
    Confirmed,
    /// Os dados do golpe anterior no jogo.
    Game,
    /// O costume da pessoa.
    Habit,
    /// Um valor comum para aquele tipo de golpe.
    Rough,
}

/// Um golpe do ritmo; `frames` contam do golpe anterior, e o primeiro tem 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Beat {
    pub step: usize,
    pub frames: u32,
    pub source: Source,
}

/// Do aperto do Drive Rush até o primeiro golpe poder sair: a pausa da tela e o início da corrida.
const AFTER_RUSH: u32 = 20;

/// Sem dados do golpe anterior: quanto esperar pelo tipo dele.
fn rough(previous: &Step, wait: bool) -> u32 {
    match &previous.loosely {
        Some(Loosely::Super(_)) => 180,
        Some(Loosely::DriveImpact) => 87,
        Some(Loosely::Air { .. }) => 28,
        Some(Loosely::DriveRush) => AFTER_RUSH,
        None if previous.is_special() || previous.buttons.len() != 2 => 60,
        None if !wait => 18,
        None => match previous.buttons.as_bytes()[0] {
            b'L' => 25,
            b'M' => 32,
            _ => 48,
        },
    }
}

/// Um passo que não é golpe e leva tempo: pulo, corrida, direção solta. "PC" e "CH" só descrevem a situação.
fn takes_time(step: &Step) -> bool {
    !step.verifiable && (!step.motion.is_empty() || matches!(step.label.as_str(), "dash" | "HJC"))
}

fn from_game(fighter: &str, steps: &[Step], before: usize, i: usize) -> (u32, Source) {
    let (previous, step) = (&steps[before], &steps[i]);
    let link = steps[before + 1..=i].iter().rev().map(|s| s.link).find(|&l| l != Link::Loose);
    let wait = !matches!(link, Some(Link::Cancel | Link::Chain));
    let odd = steps[before + 1..i].iter().any(takes_time) || step.label.contains("dl.");
    let on_ground = !matches!(step.loosely, Some(Loosely::Air { airborne: false }));
    let known = if previous.loosely == Some(Loosely::DriveRush) {
        Some(AFTER_RUSH)
    } else {
        move_time(fighter, steps, before).map(|(_, over, cancel)| if wait { over } else { cancel })
    };
    let frames = known.unwrap_or_else(|| rough(previous, wait));
    let frames = if odd || !on_ground { frames + 12 } else { frames };
    // o jogo já não aceitaria o cancelamento depois disto
    let frames = step.late_after.map_or(frames, |last| frames.min(last.saturating_sub(4)));
    (frames, if known.is_some() && !odd && on_ground { Source::Game } else { Source::Rough })
}

/// O ritmo inteiro. `None` quando não há o que ensinar: um golpe só, ou nenhum tempo além do aproximado.
pub fn rhythm(fighter: &str, steps: &[Step], tempo: Option<&Tempo>) -> Option<Vec<Beat>> {
    let own = |i: usize| {
        let t = tempo?;
        let ms = t.gaps.get(i).copied().flatten()?;
        let source = if t.confirmed { Source::Confirmed } else { Source::Habit };
        Some((u32::try_from(frames(ms)).ok()?, source))
    };
    let mut beats: Vec<Beat> = Vec::new();
    for i in (0..steps.len()).filter(|&i| steps[i].verifiable) {
        let (frames, source) = match beats.last() {
            None => (0, Source::Game),
            Some(before) => match (own(i), from_game(fighter, steps, before.step, i)) {
                (Some(own @ (_, Source::Confirmed)), _) => own,
                (_, game @ (_, Source::Game)) => game,
                (Some(own), _) => own,
                (None, rough) => rough,
            },
        };
        beats.push(Beat { step: i, frames, source });
    }
    beats.iter().skip(1).any(|b| b.source != Source::Rough).then_some(beats)
}
