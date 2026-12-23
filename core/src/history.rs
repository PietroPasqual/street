//! O que ficou de cada combo de um dia para o outro: acertos por dia e o ritmo da pessoa, que diz se um golpe
//! saiu cedo ou tarde.
//!
//! O app não vê a tela. "Cedo" e "tarde" são sempre em relação a um acerto que a pessoa confirmou ou, sem ele, ao
//! costume dela; por isso avisam e nunca reprovam.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::hud::Mode;
use crate::input::combo::{Link, Loosely, Step};
use crate::input::log::frames;
use crate::session::Tally;

pub const HISTORY_KEY: &str = "hitconfirm:historico";
/// Dias de treino guardados por combo.
pub const KEEP_DAYS: usize = 60;
/// Acertos guardados para tirar o costume.
const KEEP_HITS: usize = 20;
/// Acertos que o costume precisa: com menos, um escorregão vira referência.
pub const MIN_HITS: usize = 5;
/// Diferença, em frames, que já vale um aviso. O jogo guarda um golpe apertado até 4 frames antes da hora.
const PACE_FRAMES: i64 = 5;
/// Tentativas e dias parado para um combo entrar em "Para revisar".
const REVIEW_ATTEMPTS: u32 = 5;
const REVIEW_DAYS: i32 = 7;
/// Uma conta maior que esta num dia só pode ser arquivo estragado.
const MAX_ATTEMPTS: u32 = 100_000;

/// Um dia de treino de um combo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Day {
    /// Dias desde 01/01/1970, no fuso do computador.
    pub day: i32,
    #[serde(default)]
    pub train: Tally,
    #[serde(default)]
    pub fight: Tally,
    /// Maior sequência de acertos do dia, no Treino.
    #[serde(default)]
    pub best: u32,
}

impl Day {
    pub fn of(&self, mode: Mode) -> Tally {
        match mode {
            Mode::Train => self.train,
            Mode::Fight => self.fight,
        }
    }

    fn sane(&self) -> bool {
        [self.train, self.fight].iter().all(|t| t.hits <= t.attempts && t.attempts <= MAX_ATTEMPTS)
    }
}

/// Os ms entre cada golpe e o anterior, um por passo; `None` no que abre o combo e no que o app não lê.
type Gaps = Vec<Option<u32>>;

/// O ritmo com que os golpes são comparados.
#[derive(Clone, Debug, PartialEq)]
pub struct Tempo {
    pub gaps: Vec<Option<f64>>,
    /// Veio de um acerto que a pessoa viu pegar no jogo, e não do costume.
    pub confirmed: bool,
}

/// O histórico de um combo.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Practice {
    #[serde(default, deserialize_with = "read_days")]
    days: Vec<Day>,
    /// Os tempos dos últimos acertos, do mais antigo para o mais novo.
    #[serde(default)]
    hits: Vec<Gaps>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    confirmed: Option<Gaps>,
    /// Tempos que a simulação reprovou e a pessoa viu pegar no jogo, um por passo.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    taught: Gaps,
}

/// Um dia estragado sai sozinho, sem levar os outros.
fn read_days<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Vec<Day>, D::Error> {
    let items = Vec::<Value>::deserialize(from)?;
    Ok(items.into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect())
}

/// Um tempo medido; `None` no que não pode ser um intervalo entre dois apertos.
fn whole_ms(gap: f64) -> Option<u32> {
    (gap.is_finite() && gap >= 0.0).then(|| gap.round() as u32)
}

fn sum(tallies: impl Iterator<Item = Tally>) -> Tally {
    tallies.fold(Tally::default(), |a, b| Tally { attempts: a.attempts + b.attempts, hits: a.hits + b.hits })
}

impl Practice {
    /// Do dia mais antigo para o mais novo.
    pub fn days(&self) -> &[Day] {
        &self.days
    }

    pub fn total(&self, mode: Mode) -> Tally {
        sum(self.days.iter().map(|d| d.of(mode)))
    }

    /// Os acertos feitos com o combo do tamanho que ele tem hoje: uma atualização pode tê-lo mudado.
    fn usable(&self, steps: usize) -> impl Iterator<Item = &Gaps> {
        self.hits.iter().filter(move |g| g.len() == steps)
    }

    /// Acertos que faltam para o costume valer.
    pub fn missing_hits(&self, steps: usize) -> usize {
        MIN_HITS.saturating_sub(self.usable(steps).count())
    }

    /// O ritmo de referência de um combo com `steps` passos.
    pub fn tempo(&self, steps: usize) -> Option<Tempo> {
        let ms = |g: Option<u32>| g.map(f64::from);
        if let Some(gaps) = self.confirmed.as_ref().filter(|g| g.len() == steps) {
            return Some(Tempo { gaps: gaps.iter().copied().map(ms).collect(), confirmed: true });
        }
        if self.missing_hits(steps) > 0 {
            return None;
        }
        let median = |i: usize| {
            let mut seen: Vec<u32> = self.usable(steps).filter_map(|g| g[i]).collect();
            seen.sort_unstable();
            ms(seen.get(seen.len() / 2).copied())
        };
        Some(Tempo { gaps: (0..steps).map(median).collect(), confirmed: false })
    }

    /// Quantos passos valem pelo que a pessoa viu, e não pela simulação.
    pub fn taught(&self, steps: usize) -> usize {
        if self.taught.len() == steps { self.taught.iter().flatten().count() } else { 0 }
    }

    /// Passa para os passos o que a pessoa já viu pegar: vale mais que a simulação.
    pub fn prove(&self, steps: &mut [Step]) {
        let count = steps.len();
        for gaps in self.confirmed.iter().chain([&self.taught]).filter(|g| g.len() == count) {
            for (step, ms) in steps.iter_mut().zip(gaps) {
                let seen = ms.and_then(|ms| u32::try_from(frames(f64::from(ms))).ok());
                step.proven = seen.or(step.proven);
            }
        }
    }

    /// Tira o que um arquivo mexido à mão pode trazer de impossível.
    fn cleaned(mut self) -> Practice {
        self.days.retain(Day::sane);
        self.days.sort_by_key(|d| d.day);
        // o mesmo dia escrito duas vezes: as contas se somam, e nenhum treino se perde
        self.days.dedup_by(|again, kept| {
            let same = again.day == kept.day;
            if same {
                kept.train = sum([kept.train, again.train].into_iter());
                kept.fight = sum([kept.fight, again.fight].into_iter());
                kept.best = kept.best.max(again.best);
            }
            same
        });
        self.trim();
        self
    }

    fn trim(&mut self) {
        let old_days = self.days.len().saturating_sub(KEEP_DAYS);
        self.days.drain(..old_days);
        let old_hits = self.hits.len().saturating_sub(KEEP_HITS);
        self.hits.drain(..old_hits);
    }
}

/// Um combo treinado que ficou parado.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stale {
    pub combo_id: String,
    pub days: i32,
    pub tally: Tally,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct History {
    combos: BTreeMap<String, Practice>,
}

impl History {
    pub fn is_empty(&self) -> bool {
        self.combos.is_empty()
    }

    /// Quantos combos têm histórico.
    pub fn len(&self) -> usize {
        self.combos.len()
    }

    pub fn practice(&self, combo_id: &str) -> Option<&Practice> {
        self.combos.get(combo_id)
    }

    /// Conta uma tentativa; `streak` são os acertos seguidos com ela.
    pub fn record(&mut self, combo_id: &str, day: i32, mode: Mode, success: bool, streak: u32) {
        let practice = self.combos.entry(combo_id.to_owned()).or_default();
        let at = practice.days.partition_point(|d| d.day < day);
        if practice.days.get(at).is_none_or(|d| d.day != day) {
            practice.days.insert(at, Day { day, ..Day::default() });
        }
        let today = &mut practice.days[at];
        match mode {
            Mode::Train => today.train.count(success),
            Mode::Fight => today.fight.count(success),
        }
        today.best = today.best.max(streak);
        practice.trim();
    }

    /// Guarda os tempos de um acerto no Treino.
    pub fn hit(&mut self, combo_id: &str, gaps: &[Option<f64>]) {
        let practice = self.combos.entry(combo_id.to_owned()).or_default();
        practice.hits.push(gaps.iter().map(|g| g.and_then(whole_ms)).collect());
        practice.trim();
    }

    /// O último acerto pegou no jogo: o tempo dele vira a referência. `false` se não há acerto guardado.
    pub fn confirm(&mut self, combo_id: &str) -> bool {
        let Some(practice) = self.combos.get_mut(combo_id) else { return false };
        let last = practice.hits.last().cloned();
        let found = last.is_some();
        practice.confirmed = last.or(practice.confirmed.take());
        found
    }

    /// O golpe que a simulação reprovou pegou no jogo: `gap` são os ms entre o aperto anterior e o dele.
    pub fn teach(&mut self, combo_id: &str, steps: usize, step: usize, gap: f64) {
        let Some(gap) = whole_ms(gap) else { return };
        let practice = self.combos.entry(combo_id.to_owned()).or_default();
        if practice.taught.len() != steps {
            practice.taught = vec![None; steps];
        }
        if let Some(own) = practice.taught.get_mut(step) {
            *own = Some(gap);
        }
    }

    /// Esquece o que a pessoa confirmou e volta aos tempos do jogo e ao costume.
    pub fn forget_confirmed(&mut self, combo_id: &str) {
        if let Some(practice) = self.combos.get_mut(combo_id) {
            practice.confirmed = None;
            practice.taught.clear();
        }
    }

    /// Os golpes do combo mudaram: o ritmo da rota antiga não serve para a nova. Os dias de treino ficam.
    pub fn forget_rhythm(&mut self, combo_id: &str) {
        self.forget_confirmed(combo_id);
        if let Some(practice) = self.combos.get_mut(combo_id) {
            practice.hits.clear();
        }
    }

    /// O combo foi apagado: outro com o mesmo nome começa do zero.
    pub fn forget(&mut self, combo_id: &str) {
        self.combos.remove(combo_id);
    }

    /// Combos treinados e parados há dias, dos mais treinados para os menos.
    pub fn stale(&self, today: i32) -> Vec<Stale> {
        let mut out: Vec<Stale> = self
            .combos
            .iter()
            .filter_map(|(id, p)| {
                let tally = p.total(Mode::Train);
                let days = today - p.days.last()?.day;
                (days >= REVIEW_DAYS && tally.attempts >= REVIEW_ATTEMPTS).then(|| Stale {
                    combo_id: id.clone(),
                    days,
                    tally,
                })
            })
            .collect();
        out.sort_by_key(|s| (std::cmp::Reverse(s.tally.attempts), std::cmp::Reverse(s.days)));
        out
    }
}

/// Lê o texto salvo; o combo com registro estragado perde só o dele.
pub fn load_history(raw: Option<&str>) -> History {
    let data = raw.and_then(|r| serde_json::from_str::<Value>(r).ok());
    let Some(combos) = data.as_ref().and_then(|d| d.get("combos")).and_then(Value::as_object) else {
        return History::default();
    };
    let read = |v: &Value| serde_json::from_value::<Practice>(v.clone()).ok().map(Practice::cleaned);
    History { combos: combos.iter().filter_map(|(id, v)| Some((id.clone(), read(v)?))).collect() }
}

pub fn save_history(h: &History) -> String {
    serde_json::to_string(h).unwrap_or_default()
}

/// Um golpe fora do ritmo de referência, em frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pace {
    Early(i64),
    Late(i64),
}

impl Pace {
    fn detail(self, confirmed: bool) -> String {
        let than = if confirmed { "do tempo confirmado" } else { "do seu costume" };
        match self {
            Pace::Early(f) => format!("{f}f antes {than}"),
            Pace::Late(f) => format!("{f}f depois {than}"),
        }
    }

    /// No próprio passo: "Cedo: 7f antes do seu costume".
    pub fn text(self, confirmed: bool) -> String {
        let label = if matches!(self, Pace::Early(_)) { "Cedo" } else { "Tarde" };
        format!("{label}: {}", self.detail(confirmed))
    }

    /// Longe do passo: "Passo 3 cedo: 7f antes do seu costume". `step` conta do zero.
    pub fn text_at(self, step: usize, confirmed: bool) -> String {
        let label = if matches!(self, Pace::Early(_)) { "cedo" } else { "tarde" };
        format!("Passo {} {label}: {}", step + 1, self.detail(confirmed))
    }
}

/// Compara o tempo de um golpe com o de referência, os dois em ms.
pub fn pace(gap: f64, usual: f64) -> Option<Pace> {
    match frames(gap - usual) {
        late if late >= PACE_FRAMES => Some(Pace::Late(late)),
        early if early <= -PACE_FRAMES => Some(Pace::Early(-early)),
        _ => None,
    }
}

/// O passo `i` só sai se o golpe anterior já acabou? Em cancelamento e sequência o jogo guarda o comando, e depois de
/// um Drive Rush apertar antes só encurta a corrida.
pub fn timed(steps: &[Step], i: usize) -> bool {
    if !steps.get(i).is_some_and(|s| s.verifiable && s.link == Link::Link) {
        return false;
    }
    let before = steps[..i].iter().rev().find(|s| s.verifiable);
    before.is_some_and(|b| b.loosely != Some(Loosely::DriveRush))
}

/// A simulação tem os tempos dos dois golpes: é ela que diz se o passo `i` saiu cedo ou tarde.
pub fn simulated(steps: &[Step], i: usize) -> bool {
    let before = steps[..i].iter().rev().find(|s| s.verifiable);
    steps[i].game.is_some() && before.is_some_and(|b| b.game.is_some())
}

/// Dia e mês de um dia contado desde 01/01/1970: "22/12".
pub fn date_label(day: i32) -> String {
    // calendário gregoriano contado a partir de março, em ciclos de 400 anos (146.097 dias)
    let shifted = i64::from(day) + 719_468;
    let in_era = shifted.rem_euclid(146_097);
    let year = (in_era - in_era / 1_460 + in_era / 36_524 - in_era / 146_096) / 365;
    let in_year = in_era - (365 * year + year / 4 - year / 100);
    let month = (5 * in_year + 2) / 153;
    let date = in_year - (153 * month + 2) / 5 + 1;
    format!("{date:02}/{:02}", if month < 10 { month + 3 } else { month - 9 })
}
