//! Treino de confirmação: terminar o combo só quando o primeiro golpe acertou e segurar quando defenderam.
use crate::input::combo::{Link, Loosely, Step};
use crate::input::judge::{Break, Verdict};
use crate::input::log::frames;
use crate::rhythm::{rhythm, startup};
use crate::session::Tally;

/// Ninguém reage a um sinal em menos que isto: a decisão veio antes dele.
const FASTEST_MS: f64 = 100.0;
/// Quando a wiki não tem o início do golpe.
const COMMON_STARTUP: u32 = 8;

/// O passo em que se decide: o primeiro cancelamento depois do golpe que abre o combo.
pub fn decision(steps: &[Step]) -> Option<usize> {
    let first = steps.iter().position(|s| s.verifiable)?;
    if !matches!(steps[first].loosely, None | Some(Loosely::Air { .. })) {
        return None;
    }
    (first + 1..steps.len()).find(|&i| steps[i].verifiable && steps[i].link == Link::Cancel && steps[i].cancels())
}

/// Do primeiro aperto até o golpe encostar: é quando o sinal aparece.
pub fn signal_after(fighter: &str, steps: &[Step]) -> u32 {
    let first = steps.iter().position(|s| s.verifiable).unwrap_or(0);
    if steps.is_empty() { COMMON_STARTUP } else { startup(fighter, steps, first).unwrap_or(COMMON_STARTUP) }
}

/// Mais ou menos quantos frames há entre o sinal e a última hora de cancelar.
pub fn time_to_decide(fighter: &str, steps: &[Step]) -> Option<u32> {
    let at = decision(steps)?;
    let before: u32 = rhythm(fighter, steps, None)?.iter().filter(|b| b.step < at).map(|b| b.frames).sum();
    // o mesmo limite que a simulação usa para fechar o cancelamento
    let last = steps[..at].iter().rev().find(|s| s.verifiable).and_then(|s| s.game?.last);
    (before + last.or(steps[at].late_after)?).checked_sub(signal_after(fighter, steps))
}

/// Uma rodada: o que foi sorteado e quando o sinal apareceu, no relógio dos apertos.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Round {
    pub started_at: f64,
    /// `true`: o golpe acertou. `false`: defenderam.
    pub hit: bool,
    /// `None` enquanto o sinal não apareceu.
    pub signal_at: Option<f64>,
}

/// Como a rodada acabou.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// Acertou e a pessoa terminou; o valor é a reação em frames.
    Finished(i64),
    /// Defenderam e a pessoa segurou.
    Held,
    /// O cancelamento saiu antes de dar para ver o sinal.
    Guessed,
    /// Terminou em cima da defesa.
    Unsafe,
    /// Acertou, mas o cancelamento não veio.
    Dropped,
    /// Quebrou antes da decisão: não conta.
    Broken(String),
}

impl Outcome {
    pub fn right(&self) -> bool {
        matches!(self, Outcome::Finished(_) | Outcome::Held)
    }

    pub fn text(&self) -> String {
        match self {
            Outcome::Finished(f) => format!("Confirmou! Reação de {f}f"),
            Outcome::Held => "Segurou bem: estava defendido".to_owned(),
            Outcome::Guessed => "Saiu antes do sinal: espere para ver".to_owned(),
            Outcome::Unsafe => "Soltou na defesa: era para segurar".to_owned(),
            Outcome::Dropped => "Acertou, mas o final não veio a tempo".to_owned(),
            Outcome::Broken(why) => format!("Não contou. {}", why.trim_end_matches('.')),
        }
    }
}

/// O resultado de uma rodada terminada. `verdict` julga os passos até a decisão, que é o último deles.
pub fn review(round: &Round, verdict: &Verdict) -> Option<Outcome> {
    if verdict.started_at != Some(round.started_at) || !verdict.done {
        return None;
    }
    if verdict.success {
        let pressed_at = round.started_at + verdict.steps.iter().filter_map(|s| s.gap).sum::<f64>();
        let reaction = round.signal_at.map(|at| pressed_at - at).filter(|&ms| ms >= FASTEST_MS);
        return Some(match reaction {
            Some(ms) if round.hit => Outcome::Finished(frames(ms)),
            Some(_) => Outcome::Unsafe,
            None => Outcome::Guessed,
        });
    }
    let last = verdict.finished.last()?;
    let why = verdict.steps.iter().find_map(|s| s.reason.clone()).unwrap_or_default();
    Some(match (last.failed_step == Some(verdict.steps.len() - 1), round.hit, last.broke) {
        (false, ..) => Outcome::Broken(why),
        (true, false, Some(Break::Missing)) => Outcome::Held,
        // tentou o cancelamento e errou o comando: a decisão já foi a de terminar
        (true, false, Some(Break::Motion | Break::Early | Break::Late)) => Outcome::Unsafe,
        // o mesmo com outro botão: o movimento mostra que era o cancelamento, e não um golpe qualquer
        (true, false, _) if last.closeness >= 2 => Outcome::Unsafe,
        (true, false, _) => Outcome::Broken(why),
        (true, true, _) => Outcome::Dropped,
    })
}

/// A conta do treino.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Score {
    /// Rodadas em que o golpe acertou.
    pub hit: Tally,
    /// Rodadas em que defenderam.
    pub blocked: Tally,
    reactions: i64,
}

impl Score {
    /// Conta uma rodada; a que quebrou antes da decisão fica de fora.
    pub fn count(&mut self, round: &Round, outcome: &Outcome) {
        if matches!(outcome, Outcome::Broken(_)) {
            return;
        }
        if round.hit { &mut self.hit } else { &mut self.blocked }.count(outcome.right());
        if let Outcome::Finished(f) = outcome {
            self.reactions += f;
        }
    }

    /// Reação média em frames.
    pub fn reaction(&self) -> Option<i64> {
        (self.hit.hits > 0).then(|| (self.reactions as f64 / f64::from(self.hit.hits)).round() as i64)
    }
}
