//! O juiz durante a luta: o lado troca o tempo todo e quase tudo o que se aperta não é tentativa de combo.
use super::combo::Step;
use super::judge::{Attempt, Break, Verdict, judge};
use super::sim::unsure;
use super::types::Entry;
use crate::session::Side;

/// Uma tentativa que conta na luta; `side` é `None` quando o combo é igual dos dois lados.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FightAttempt {
    pub attempt: Attempt,
    pub side: Option<Side>,
    /// Em qual das duas leituras ela está, para achar o motivo.
    mirrored: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fight {
    /// Da mais antiga para a mais nova. Uma tentativa só entra quando nenhuma leitura do mesmo momento está aberta.
    pub attempts: Vec<FightAttempt>,
    /// Há um combo em andamento: o relógio precisa andar para ele vencer.
    pub live: bool,
    /// Por que a tentativa mais nova quebrou.
    pub reason: Option<String>,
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

/// O quanto a tentativa andou: a leitura do lado certo é a que vai mais longe.
fn progress(a: &Attempt) -> (bool, usize, usize) {
    (a.success, a.hits, a.closeness)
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
    let readings = [judge(&steps, entries, now), judge(&steps, &mirror(entries), now)];
    let open = |v: &Verdict| v.started_at.filter(|_| !v.done);
    let live = readings.iter().filter_map(open).reduce(f64::min);

    let mut found: Vec<FightAttempt> = Vec::new();
    for (v, mirrored) in readings.iter().zip([false, true]) {
        found.extend(v.finished.iter().map(|&attempt| FightAttempt {
            attempt,
            side: Some(Side::facing(!mirrored)),
            mirrored,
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
    let mut attempts: Vec<FightAttempt> = Vec::new();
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
    let reason = attempts.last().and_then(|last| {
        let v = &readings[usize::from(last.mirrored)];
        v.finished.iter().position(|a| a.started_at == last.attempt.started_at).and_then(|i| v.reasons[i].clone())
    });
    Fight { attempts, live: live.is_some(), reason }
}
