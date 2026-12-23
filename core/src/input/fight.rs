//! O juiz durante a luta: o lado troca o tempo todo e quase tudo o que se aperta não é tentativa de combo.
use super::combo::Step;
use super::judge::{Attempt, Break, Cause, Verdict, judge};
use super::log::TRAIL_MS;
use super::sim::unsure;
use super::types::Entry;
use crate::session::Side;

/// Comandos guardados por tentativa: cabe o combo mais longo, e uma partida inteira não pesa na memória.
pub const MAX_EXECUTED: usize = 40;

/// Uma tentativa que conta na luta; `side` é `None` quando o combo é igual dos dois lados.
#[derive(Clone, Debug, PartialEq)]
pub struct FightAttempt {
    pub attempt: Attempt,
    pub side: Option<Side>,
    /// O que a quebrou.
    pub cause: Option<Cause>,
    /// O que a pessoa fez, com a frente sempre em `6`, como o combo é escrito; no máximo [`MAX_EXECUTED`].
    pub executed: Vec<Entry>,
}

impl FightAttempt {
    /// Por que ela quebrou, em palavras.
    pub fn reason(&self) -> Option<String> {
        self.cause.as_ref().map(ToString::to_string)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fight {
    /// Da mais antiga para a mais nova. Uma tentativa só entra quando nenhuma leitura do mesmo momento está aberta.
    pub attempts: Vec<FightAttempt>,
    /// Há um combo em andamento: o relógio precisa andar para ele vencer.
    pub live: bool,
}

/// Uma tentativa em uma das duas leituras.
#[derive(Clone, Copy)]
struct Found {
    attempt: Attempt,
    side: Option<Side>,
    mirrored: bool,
    /// O lugar dela entre as terminadas daquela leitura.
    index: usize,
}

/// Do movimento que abriu a tentativa até o último aperto dela.
fn executed(entries: &[Entry], a: &Attempt) -> Vec<Entry> {
    let opening = entries.partition_point(|e| e.t < a.started_at);
    let lead =
        entries[..opening].iter().rev().take_while(|e| e.press.is_empty() && a.started_at - e.t <= TRAIL_MS).count();
    let end = entries.partition_point(|e| e.t <= a.ended_at).max(opening);
    let start = (opening - lead).max(end.saturating_sub(MAX_EXECUTED));
    entries[start..end].to_vec()
}

/// Os mesmos comandos vistos do outro lado da tela.
fn mirror(entries: &[Entry]) -> Vec<Entry> {
    let flip = |dir: u8| match dir {
        1 | 4 | 7 => dir + 2,
        3 | 6 | 9 => dir - 2,
        _ => dir,
    };
    entries.iter().map(|e| Entry { dir: flip(e.dir), ..e.clone() }).collect()
}

/// Golpe solto não é tentativa: conta a que chegou ao segundo golpe, ou a que quebrou no botão certo.
fn counts(a: &Attempt) -> bool {
    a.success || a.hits >= 2 || (a.hits == 1 && matches!(a.broke, Some(Break::Motion | Break::Early | Break::Late)))
}

/// O quanto a tentativa andou: a leitura do lado certo é a que vai mais longe. A que conta vem antes da que não conta,
/// para um golpe solto lido de um lado não apagar a tentativa do outro.
fn progress(a: &Attempt) -> (bool, bool, usize, usize) {
    (a.success, counts(a), a.hits, a.closeness)
}

fn overlap(a: &Attempt, b: &Attempt) -> bool {
    a.started_at <= b.ended_at && b.started_at <= a.ended_at
}

/// Lê os comandos como se a pessoa estivesse de cada lado e fica, em cada momento, com a leitura que avançou mais.
/// `entries` vem gravado como quem olha para a direita.
pub fn judge_fight(steps: &[Step], entries: &[Entry], now: Option<f64>) -> Fight {
    // na luta não dá para saber se o primeiro golpe pegou em Counter Hit, que prende o rival por mais tempo
    let mut steps = steps.to_vec();
    unsure(&mut steps);
    let mirrored = mirror(entries);
    let seen = [entries, &mirrored];
    let readings = seen.map(|entries| judge(&steps, entries, now));
    let open = |v: &Verdict| v.started_at.filter(|_| !v.done);
    let live = readings.iter().filter_map(open).reduce(f64::min);

    let mut found: Vec<Found> = Vec::new();
    for (v, mirrored) in readings.iter().zip([false, true]) {
        found.extend(v.finished.iter().enumerate().map(|(index, &attempt)| Found {
            attempt,
            side: Some(Side::facing(!mirrored)),
            mirrored,
            index,
        }));
    }
    // o que encosta numa leitura ainda aberta espera por ela, e quem encosta nesse também
    let mut horizon = live.unwrap_or(f64::INFINITY);
    while let Some(earlier) = found
        .iter()
        .filter(|f| f.attempt.ended_at >= horizon && f.attempt.started_at < horizon)
        .map(|f| f.attempt.started_at)
        .reduce(f64::min)
    {
        horizon = earlier;
    }
    found.retain(|f| f.attempt.ended_at < horizon);

    found.sort_by(|a, b| {
        progress(&b.attempt).cmp(&progress(&a.attempt)).then(a.attempt.started_at.total_cmp(&b.attempt.started_at))
    });
    let mut attempts: Vec<Found> = Vec::new();
    for f in found {
        match attempts.iter_mut().find(|kept| kept.mirrored != f.mirrored && overlap(&kept.attempt, &f.attempt)) {
            // as duas leituras chegaram ao mesmo ponto: não dá para saber o lado
            Some(kept)
                if kept.attempt.started_at == f.attempt.started_at
                    && progress(&kept.attempt) == progress(&f.attempt) =>
            {
                kept.side = None;
            }
            Some(_) => {}
            None => attempts.push(f),
        }
    }
    attempts.retain(|f| counts(&f.attempt));
    attempts.sort_by(|a, b| a.attempt.started_at.total_cmp(&b.attempt.started_at));
    let attempts = attempts
        .into_iter()
        .map(|f| FightAttempt {
            attempt: f.attempt,
            side: f.side,
            cause: readings[usize::from(f.mirrored)].causes[f.index].clone(),
            executed: executed(seen[usize::from(f.mirrored)], &f.attempt),
        })
        .collect();
    Fight { attempts, live: live.is_some() }
}
