//! O lutador invisível: repete a tentativa quadro a quadro com os tempos do jogo, para saber se cada golpe teria saído
//! e se ainda pegaria o rival em combo.
//!
//! O rival é um boneco de treino: fica parado e só se mexe quando apanha. A cada tentativa os dois voltam à distância que
//! o golpe pede, então a distância nunca reprova; o que conta é se ele está preso, no ar ou já de pé.
//!
//! Só reprova o que não daria certo de jeito nenhum. O app e o jogo não contam o frame no mesmo instante, então o que
//! cai na beirada passa com um aviso; e onde a wiki não tem o número, a simulação não opina.
use super::combo::{Link, Loosely, Step};
use super::log::FRAME_MS;
use super::types::Button;
use crate::rhythm::MoveTime;

/// O jogo guarda um aperto feito até 4 frames antes de o golpe anterior acabar.
/// <https://wiki.supercombo.gg/w/Street_Fighter_6/Game_Data#Input_Buffer>
const BUFFER: f64 = 4.0;
/// Um frame pela diferença entre os dois relógios, e um quarto pela leitura do teclado.
const SLACK: f64 = 1.25;
/// Drive Rush: a pausa da tela (10) e o começo da corrida até o golpe poder sair, na conta mais curta e na mais longa.
const RUSH: (f64, f64) = (17.0, 24.0);
/// Quanto a pausa da tela do Drive Rush segura o rival; o que sai do Parry demora mais.
const RUSH_FREEZE: f64 = 12.0;
const PARRY_RUSH_FREEZE: f64 = 20.0;
/// Em Punish Counter a pausa do impacto pode ser maior, e tudo que vem depois dela atrasa junto.
const PUNISH_PAUSE: f64 = 14.0;
/// Vantagem a mais do golpe que sai do Drive Rush, e em Counter Hit.
const RUSH_BONUS: f64 = 4.0;
const COUNTER_BONUS: f64 = 2.0;
/// Sem o tempo do golpe anterior, quanto o jogo pode ter segurado este aperto.
const HELD: f64 = 40.0;
/// Folga do golpe atrasado de propósito (`dl.`).
const DELAY: f64 = 24.0;
/// Com o rival caindo, quantos frames de demora já podem deixar ele baixo demais.
const FALLING: f64 = 10.0;
/// Com menos frames que isto para ele acabar de levantar, também: nos combos do app sobram 5 ou mais.
const RISING: f64 = 4.0;

/// Por que um golpe que saiu pode não pegar no jogo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doubt {
    /// Passou por um triz.
    Edge,
    /// O rival está caindo, e se ainda dá para acertar depende da altura.
    Falling,
}

/// O que o jogo faria com um aperto.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fate {
    /// O golpe sai e pega no rival.
    Comes { doubt: Option<Doubt> },
    /// Cedo demais: o jogo ignora o aperto. O valor é quantos frames faltavam.
    Dropped(i64),
    /// O mesmo, sem dar para dizer quanto faltava.
    Busy,
    /// O golpe pede espera (`dl.`) e saiu direto: o rival ainda não está onde ele pega.
    Rushed,
    /// O golpe sai, mas o rival já se defende.
    Late(i64),
    /// O golpe sai, mas o rival, que tinha caído, já se levantou.
    GotUp(i64),
    /// O golpe anterior já não aceitava cancelamento.
    Closed(i64),
}

impl Fate {
    /// O jogo não faz nada com o aperto, e ainda dá para apertar de novo.
    pub(crate) fn ignored(&self) -> bool {
        matches!(self, Fate::Dropped(_) | Fate::Busy)
    }
}

/// Um instante que só se conhece entre dois limites, em frames.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Span {
    from: f64,
    to: f64,
}

impl Span {
    fn at(t: f64) -> Span {
        Span { from: t, to: t }
    }
    fn plus(self, frames: f64) -> Span {
        Span { from: self.from + frames, to: self.to + frames }
    }
    /// O golpe começa no aperto ou, se ele veio antes, assim que der.
    fn or_later(self, press: f64) -> Span {
        Span { from: self.from.max(press), to: self.to.max(press) }
    }
}

/// A luta logo depois do último golpe que saiu.
#[derive(Clone, Copy, Debug)]
pub struct Sim {
    step: usize,
    /// O último aperto que valeu.
    press: f64,
    /// Quando aquele golpe começou.
    began: Span,
    /// Quando o rival volta a se defender. `None`: não dá para saber.
    rival: Option<f64>,
    airborne: bool,
    /// Um golpe com certeza tirou o rival do chão.
    fell: bool,
    /// Quanto a pausa do último golpe pode ter passado do normal.
    pause: f64,
}

fn whole(frames: f64) -> i64 {
    (frames.ceil() as i64).max(1)
}

pub(crate) fn is_light(step: &Step) -> bool {
    !step.is_special() && matches!(Button::from_id(&step.buttons), Some(Button::LP | Button::LK))
}

/// Entre um golpe e o outro há algo que leva tempo e o app não mede: pulo, corrida, andar.
fn moved_between(steps: &[Step], before: usize, i: usize) -> bool {
    steps[before + 1..i].iter().any(|s| !matches!(s.label.as_str(), "PC" | "CH"))
}

fn delay(step: &Step) -> f64 {
    if step.label.contains("dl.") { DELAY } else { 0.0 }
}

/// Para quando não se sabe como o primeiro golpe pegou (na luta, ou num trecho do meio do combo): a simulação deixa de
/// dizer até quando o rival fica preso.
pub fn unsure(steps: &mut [Step]) {
    if let Some(game) = steps.iter_mut().find(|s| s.verifiable).and_then(|s| s.game.as_mut()) {
        (game.free, game.punished) = (None, None);
    }
}

impl Sim {
    /// O combo abriu no passo `i`, com o aperto em `t` ms.
    pub fn open(steps: &[Step], i: usize, t: f64) -> Sim {
        let press = t / FRAME_MS;
        let blank =
            Sim { step: i, press, began: Span::at(press), rival: None, airborne: false, fell: false, pause: 0.0 };
        blank.landed(steps, i, press, Span::at(press), None)
    }

    /// O golpe `i` acertou: atualiza até quando o rival está preso.
    fn landed(self, steps: &[Step], i: usize, press: f64, began: Span, before: Option<usize>) -> Sim {
        let step = &steps[i];
        let next = Sim { step: i, press, began, ..self };
        if step.loosely == Some(Loosely::DriveRush) {
            let freeze = if step.link == Link::Cancel { RUSH_FREEZE } else { PARRY_RUSH_FREEZE };
            return Sim { rival: self.rival.map(|r| r + freeze), pause: 0.0, ..next };
        }
        if matches!(step.loosely, Some(Loosely::Super(_) | Loosely::DriveImpact)) {
            return Sim { rival: None, airborne: true, pause: 0.0, ..next };
        }
        let Some(game) = step.game else { return Sim { rival: None, pause: 0.0, ..next } };
        // a condição vale para o primeiro golpe depois dela, mesmo com um Drive Rush no meio
        let since = steps[..i].iter().rposition(|s| s.verifiable && s.loosely != Some(Loosely::DriveRush));
        let state = |label: &str| steps[since.map_or(0, |at| at + 1)..i].iter().any(|s| s.label == label);
        let (free, knocks) = if state("PC") { (game.punished, game.punish_knocks) } else { (game.free, game.knocks) };
        let rushed = before.is_some_and(|b| steps[b].loosely == Some(Loosely::DriveRush)) && !step.is_special();
        let bonus = if rushed { RUSH_BONUS } else { 0.0 } + if state("CH") { COUNTER_BONUS } else { 0.0 };
        let pause = if state("PC") { PUNISH_PAUSE } else { 0.0 };
        // no ar, a vantagem depende da altura
        let rival = free.filter(|_| !self.airborne).map(|f| began.to + f64::from(f) + bonus + pause);
        Sim { rival, airborne: self.airborne || knocks || rival.is_none(), fell: self.fell || knocks, pause, ..next }
    }

    fn game(&self, steps: &[Step]) -> Option<MoveTime> {
        steps[self.step].game
    }

    /// `frames` depois de o último golpe começar, contando com a pausa.
    fn after(&self, frames: u32) -> Span {
        let at = self.began.plus(f64::from(frames));
        Span { to: at.to + self.pause, ..at }
    }

    /// Quando o golpe anterior acaba e o seguinte pode começar.
    fn ready(&self, steps: &[Step], i: usize) -> Option<Span> {
        if moved_between(steps, self.step, i) {
            return None;
        }
        if steps[self.step].loosely == Some(Loosely::DriveRush) {
            return Some(Span { from: self.began.from + RUSH.0, to: self.began.to + RUSH.1 });
        }
        self.game(steps).map(|g| self.after(g.over))
    }

    /// Antes disto o lutador com certeza ainda está no golpe anterior. Correr até o rival também espera ele acabar.
    fn busy_until(&self, steps: &[Step], i: usize) -> Option<f64> {
        let waits = |s: &Step| matches!(s.label.as_str(), "PC" | "CH" | "dash" | "66");
        if steps[i].link == Link::Loose || !steps[self.step + 1..i].iter().all(waits) {
            return None;
        }
        let last = &steps[self.step];
        // um especial que se corta com a própria corrida não espera acabar
        if steps[i - 1].label == "dash" && last.game.is_some_and(|g| last.is_special() && g.cancels && !g.super_only) {
            return None;
        }
        let over = last.game.map(|g| g.over).or(last.at_least)?;
        Some(self.began.from + f64::from(over))
    }

    /// O passo `i` pode cortar o golpe anterior, esteja escrito assim ou não?
    fn cuts(&self, steps: &[Step], i: usize) -> bool {
        let step = &steps[i];
        !self.after_rush(steps) && matches!(step.link, Link::Cancel | Link::Chain)
            || self.game(steps).is_some_and(|g| {
                g.cancels && step.cancels() && (!g.super_only || matches!(step.loosely, Some(Loosely::Super(_))))
                    || g.chains && is_light(step)
                    // a vírgula é de quem espera o golpe acabar, e não da sequência dele
                    || g.follows && step.link != Link::Link && !step.cancels()
            })
    }

    /// Até quando o golpe anterior aceita o corte, e a folga dessa conta.
    fn closes(&self, steps: &[Step], i: usize) -> Option<(f64, f64)> {
        let step = &steps[i];
        if !self.cuts(steps, i) || moved_between(steps, self.step, i) {
            return None;
        }
        let game = self.game(steps);
        let last = game.and_then(|g| g.last).map(|last| (self.after(last).to, SLACK));
        // sem o número deste golpe, vale o limite comum, que já tem folga
        let last = last.or_else(|| step.late_after.map(|f| (self.after(f).to, 1.0 / FRAME_MS)));
        let last = last.or_else(|| game.filter(|_| step.link != Link::Cancel).map(|g| (self.after(g.over).to, SLACK)));
        last.map(|(end, slack)| (end + delay(step), slack))
    }

    /// O último aperto que ainda pega o rival, sem folga. `None` também quando nem o aperto perfeito pegaria: aí é a
    /// tabela que não descreve a situação.
    fn reaches(&self, steps: &[Step], i: usize, soonest: f64) -> Option<f64> {
        let step = &steps[i];
        if matches!(step.loosely, Some(Loosely::Air { .. } | Loosely::DriveRush)) {
            return None;
        }
        let startup = f64::from(step.game?.startup);
        let last = self.rival? - startup;
        (soonest <= last).then_some(last + delay(step))
    }

    fn cut_starts(&self, steps: &[Step], i: usize) -> Option<Span> {
        let game = self.game(steps)?;
        let soonest = self.after(game.cancel);
        // na sequência o segundo golpe pode esperar o primeiro acabar
        let to = if steps[i].link == Link::Cancel { soonest.to } else { self.after(game.over).to };
        Some(Span { from: soonest.from, to: to.max(soonest.to) })
    }

    /// O que o jogo faria com o aperto do passo `i` em `t` ms, e quando o golpe começaria.
    fn play(&self, steps: &[Step], i: usize, t: f64) -> (Fate, Span) {
        let step = &steps[i];
        let press = t / FRAME_MS;
        let unknown = Span { from: press, to: press + HELD };
        let ready = self.ready(steps, i);
        let sure = |starts| (Fate::Comes { doubt: None }, starts);
        let rushed = |soonest: f64| step.label.contains("dl.") && press < soonest - SLACK;
        if matches!(step.loosely, Some(Loosely::Air { .. })) {
            return sure(unknown);
        }
        // `soonest`: quando o golpe começaria com o aperto perfeito
        let hits = |soonest: f64, starts: Span| match self.reaches(steps, i, soonest) {
            Some(last) if starts.from > last + SLACK => {
                let after = whole(starts.from - last);
                (if self.fell { Fate::GotUp(after) } else { Fate::Late(after) }, starts)
            }
            Some(last) => {
                let doubt = if starts.from > last {
                    Some(Doubt::Edge)
                } else {
                    (self.fell && starts.from > last - delay(step) - RISING).then_some(Doubt::Falling)
                };
                (Fate::Comes { doubt }, starts)
            }
            None => sure(starts),
        };
        if self.cuts(steps, i) {
            let cut = self.cut_starts(steps, i);
            let starts = cut.map_or(unknown, |s| s.or_later(press));
            if cut.is_some_and(|s| rushed(s.from)) {
                return (Fate::Rushed, starts);
            }
            let closes = self.closes(steps, i);
            if closes.is_none_or(|(end, slack)| press <= end + slack) {
                // escrito como link, é pelo link que se sabe se a tabela descreve a situação; fraco com fraco emenda
                let chained = step.link != Link::Link || self.game(steps).is_some_and(|g| g.chains && is_light(step));
                let soonest = if chained { cut } else { ready };
                return hits(soonest.map_or(self.press, |s| s.from), starts);
            }
            // passou do cancelamento: só serve se ainda pegar depois de o golpe acabar
            let linked = ready.filter(|r| press >= r.from - BUFFER - SLACK && self.reaches(steps, i, r.from).is_some());
            if step.link == Link::Cancel && linked.is_none() {
                return (Fate::Closed(whole(press - closes.map_or(press, |(end, _)| end))), starts);
            }
        }
        let Some(ready) = ready else {
            return match self.busy_until(steps, i) {
                Some(busy) if press < busy - BUFFER - SLACK => (Fate::Busy, unknown),
                Some(busy) => hits(self.press, Span { from: busy.max(press), ..unknown }),
                None => hits(self.press, unknown),
            };
        };
        // na corrida do Drive Rush o jogo guarda o botão
        let missing = ready.from - BUFFER - press;
        if !self.after_rush(steps) && missing > SLACK {
            return (Fate::Dropped(whole(missing)), ready);
        }
        if rushed(ready.from) {
            return (Fate::Rushed, ready);
        }
        match hits(ready.from, ready.or_later(press)) {
            (Fate::Comes { .. }, starts) if missing > 0.0 && !self.after_rush(steps) => {
                (Fate::Comes { doubt: Some(Doubt::Edge) }, starts)
            }
            (Fate::Comes { doubt: None }, starts) if self.fell && starts.from > ready.to + delay(step) + FALLING => {
                (Fate::Comes { doubt: Some(Doubt::Falling) }, starts)
            }
            other => other,
        }
    }

    fn after_rush(&self, steps: &[Step]) -> bool {
        steps[self.step].loosely == Some(Loosely::DriveRush)
    }

    /// O mesmo, contando com o tempo que a pessoa já viu pegar no jogo.
    pub fn fate(&self, steps: &[Step], i: usize, t: f64) -> Fate {
        let fate = self.play(steps, i, t).0;
        let gap = t / FRAME_MS - self.press;
        let seen = steps[i].proven.is_some_and(|proven| match fate {
            Fate::Dropped(_) | Fate::Busy | Fate::Rushed => gap >= f64::from(proven) - SLACK,
            Fate::Late(_) | Fate::GotUp(_) | Fate::Closed(_) => gap <= f64::from(proven) + SLACK,
            Fate::Comes { .. } => true,
        });
        if seen { Fate::Comes { doubt: None } } else { fate }
    }

    /// O passo `i` saiu com o aperto em `t` ms.
    pub fn next(&self, steps: &[Step], i: usize, t: f64) -> Sim {
        let press = t / FRAME_MS;
        let began = self.play(steps, i, t).1;
        self.landed(steps, i, press, began, Some(self.step))
    }

    /// Depois deste instante, em ms, o passo `i` já não tem como dar certo.
    pub fn deadline(&self, steps: &[Step], i: usize) -> Option<f64> {
        let step = &steps[i];
        if matches!(step.loosely, Some(Loosely::Air { .. })) {
            return None;
        }
        let ready = self.ready(steps, i);
        let link = ready.and_then(|r| self.reaches(steps, i, r.from)).or_else(|| self.reaches(steps, i, self.press));
        let closes = self.closes(steps, i).filter(|_| step.link == Link::Cancel || link.is_some());
        let closes = closes.map(|(end, slack)| end + slack);
        let end = link.map(|last| last + SLACK).into_iter().chain(closes).reduce(f64::max)?;
        let proven = step.proven.map_or(end, |p| self.press + f64::from(p) + SLACK);
        Some(end.max(proven) * FRAME_MS)
    }

    /// Um botão solto agora não faria nada: o golpe anterior ainda não acabou e não emenda em outro.
    pub fn ignores(&self, steps: &[Step], i: usize, t: f64) -> bool {
        let plain = !steps[self.step].is_special() && steps[self.step].loosely.is_none();
        let alone = self.game(steps).is_some_and(|g| !g.chains && !g.follows);
        let busy = self.ready(steps, i).is_some_and(|r| r.from - BUFFER - t / FRAME_MS > SLACK);
        plain && alone && busy && steps[i].link != Link::Chain
    }
}
