//! Revisão da Luta: durante a luta o app só guarda; depois dela, cada momento diz o que saiu, o que quebrou e o que
//! treinar. Nada aqui aparece enquanto se joga.
//!
//! O app lê os comandos, não a tela: ele sabe se a sequência saiu no tempo certo, nunca se o golpe acertou.
use std::collections::{BTreeMap, VecDeque};

use crate::confirm::decision;
use crate::input::combo::Step;
use crate::input::fight::FightAttempt;
use crate::input::judge::{Break, Cause, FALLING, RUSH_DOWN, arrow, arrows, names};
use crate::input::types::Entry;
use crate::session::{Side, Tally};

/// Momentos guardados por luta; passando disso, saem os mais antigos.
pub const MAX_MOMENTS: usize = 120;

/// Uma tentativa de combo no meio da luta.
#[derive(Clone, Debug, PartialEq)]
pub struct FightMoment {
    /// Segundos desde o começo da gravação.
    pub elapsed_s: u32,
    /// `None` quando o combo é igual dos dois lados.
    pub side: Option<Side>,
    /// Golpes que saíram antes de fechar ou quebrar.
    pub hits: usize,
    pub success: bool,
    pub failed_step: Option<usize>,
    pub broke: Option<Break>,
    /// Quando foi só o tempo que falhou: os ms entre o golpe anterior e este.
    pub off_ms: Option<f64>,
    /// Saiu com um porém: na beirada, ou Drive Rush com baixo segurado.
    pub edge_warning: Option<String>,
    /// O que a pessoa apertou, com a frente sempre em `6`.
    pub executed: Vec<Entry>,
    pub card: MomentCard,
}

/// O que dizer de um momento.
#[derive(Clone, Debug, PartialEq)]
pub struct MomentCard {
    pub headline: String,
    pub what_you_did: String,
    pub how_to_improve: String,
    /// O que treinar; `None` quando não há o que corrigir.
    pub drill: Option<DrillTarget>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrillTarget {
    pub step: usize,
    pub side: Option<Side>,
}

/// O nome do golpe conferido antes do passo `i`.
fn before(steps: &[Step], i: usize) -> &str {
    let previous = steps[..i.min(steps.len())].iter().rev().find(|s| s.verifiable);
    previous.map_or("o golpe anterior", |s| s.label.as_str())
}

/// Conta a tentativa em palavras; `started_at` é quando a gravação começou.
pub fn moment(steps: &[Step], a: &FightAttempt, started_at: f64) -> FightMoment {
    let attempt = &a.attempt;
    let card = match attempt.failed_step.zip(attempt.broke) {
        Some((step, broke)) => {
            let (headline, what_you_did, how_to_improve) = failure(steps, step, broke, a.cause.as_ref(), a.side);
            MomentCard {
                headline: format!("{headline} no passo {}", step + 1),
                what_you_did,
                how_to_improve,
                drill: Some(DrillTarget { step, side: a.side }),
            }
        }
        None => success(steps, attempt.edge.filter(|_| attempt.success), a.side),
    };
    FightMoment {
        elapsed_s: ((attempt.started_at - started_at) / 1000.0).max(0.0) as u32,
        side: a.side,
        hits: attempt.hits,
        success: attempt.success,
        failed_step: attempt.failed_step,
        broke: attempt.broke,
        off_ms: attempt.off,
        edge_warning: attempt.edge.filter(|_| attempt.success).map(|(_, why)| why.to_owned()),
        executed: a.executed.clone(),
        card,
    }
}

fn success(steps: &[Step], edge: Option<(usize, &'static str)>, side: Option<Side>) -> MomentCard {
    let Some((step, why)) = edge else {
        let on = side.map(|s| format!(" no lado {}", s.label())).unwrap_or_default();
        return MomentCard {
            headline: "Saiu".to_owned(),
            what_you_did: format!("Sequência fechada com comandos e tempo limpos{on}."),
            how_to_improve: "Nada a corrigir aqui. Para fixar, treine com Misturar os que já sei ligado.".to_owned(),
            drill: None,
        };
    };
    let label = steps.get(step).map_or("", |s| s.label.as_str());
    let (what_you_did, how_to_improve) = if why == RUSH_DOWN {
        (
            format!("A sequência fechou, mas o {label} saiu com baixo segurado: no jogo pode não sair."),
            "Solte o direcional para o neutro (•) ou toque → antes de apertar MP+MK.",
        )
    } else if why == FALLING {
        (
            format!("A sequência fechou, mas o {label} saiu com o rival já caindo: no jogo pode não pegar."),
            "Aperte um pouco antes, com o rival ainda no alto.",
        )
    } else {
        (
            format!("A sequência fechou, mas o {label} passou no limite: no jogo pode não sair."),
            "Faça 5 repetições só deste trecho para o aperto cair no meio da janela, com folga.",
        )
    };
    MomentCard {
        headline: format!("Saiu, com um porém no passo {}", step + 1),
        what_you_did,
        how_to_improve: how_to_improve.to_owned(),
        drill: Some(DrillTarget { step, side }),
    }
}

/// Parou no passo em que se decide terminar ou segurar: pode ter sido uma escolha, e não um erro de execução.
fn stopped_to_confirm(steps: &[Step], i: usize, broke: Break) -> bool {
    broke == Break::Missing && decision(steps) == Some(i)
}

/// O nome do erro, o que a pessoa fez e o que melhorar.
fn failure(
    steps: &[Step],
    i: usize,
    broke: Break,
    cause: Option<&Cause>,
    side: Option<Side>,
) -> (&'static str, String, String) {
    let previous = before(steps, i);
    let step = steps.get(i).cloned().unwrap_or_default();
    let label = &step.label;
    let button = if step.buttons.is_empty() { label } else { &step.buttons };
    let on = side.map(|s| format!(" (no lado {})", s.label())).unwrap_or_default();
    match (broke, cause) {
        (Break::Early, Some(Cause::Early(n))) => (
            "Cedo",
            format!("Você apertou {button} {n}f antes de {previous} acabar: o jogo ignorou o comando."),
            format!(
                "Espere {previous} terminar antes de apertar {label}. Ouça o ritmo deste passo, ou aperte duas vezes \
                 seguidas: o jogo guarda o comando feito até 4 frames antes da hora."
            ),
        ),
        (Break::Early | Break::Late, Some(Cause::JustFrame { off })) => (
            if *off < 0 { "Cedo" } else { "Tarde" },
            format!(
                "O {label} é just frame e saiu {}f {} da janela.",
                off.abs(),
                if *off < 0 { "antes" } else { "depois" }
            ),
            format!("Repita só o {label}, sem o resto do combo, até o tempo entrar na mão."),
        ),
        (Break::Early, Some(Cause::Rushed)) => (
            "Cedo",
            format!("Você emendou o {label} direto em {previous}: o rival ainda não estava onde ele pega."),
            format!(
                "Este golpe pede atraso. Espere o rival cair um pouco depois de {previous} antes de apertar {button}."
            ),
        ),
        (Break::Early, _) => (
            "Cedo",
            format!("Você apertou {button} antes de {previous} acabar: o jogo ignorou o comando."),
            format!("Espere {previous} terminar antes de apertar {label}."),
        ),
        (Break::Late, Some(Cause::TooLate(n))) => (
            "Tarde",
            format!("O {label} saiu, mas {n}f depois do limite: no jogo o rival já voltaria a se defender."),
            format!(
                "Antecipe o aperto em uns {n}f. O jogo guarda o comando feito nos últimos 4 frames da recuperação: \
                 é melhor errar um pouco antes do que depois."
            ),
        ),
        (Break::Late, Some(Cause::GotUp(n))) => (
            "Tarde",
            format!("O {label} saiu {n}f depois do limite: no jogo o rival já teria se levantado."),
            format!(
                "Aperte antes, com o rival ainda no ar. Comece a preparar o {label} assim que {previous} derrubar."
            ),
        ),
        (Break::Late, cause) => {
            let late = match cause {
                Some(Cause::Closed(n)) => format!("{n}f depois"),
                _ => "depois".to_owned(),
            };
            let start = if step.is_special() && step.charge.is_none() {
                format!("Comece o movimento {} durante a animação de {previous}", arrows(&step.motion))
            } else {
                format!("Prepare o {label} durante a animação de {previous}")
            };
            (
                "Tarde",
                format!("Você fez {previous}, mas o {label} chegou {late} de a janela de cancelamento fechar."),
                format!("{start}, em vez de esperar para ver o golpe bater, e aperte {button} no impacto."),
            )
        }
        (Break::Button, Some(Cause::Button { expected, got })) => (
            "Botão errado",
            format!("No {label}, veio {} no lugar de {expected}.", names(got)),
            format!("Repita só a passagem de {previous} para {label}, devagar, até o dedo trocar sozinho."),
        ),
        (Break::Button, Some(Cause::Other { expected, got })) => (
            "Botão errado",
            format!("No {label}, veio {got} no lugar de {expected}."),
            format!("Repita só a passagem de {previous} para {label}, devagar, até o dedo trocar sozinho."),
        ),
        (Break::Button, _) => (
            "Botão errado",
            format!("No {label}, veio outro botão."),
            format!("Repita só a passagem de {previous} para {label}, devagar, até o dedo trocar sozinho."),
        ),
        // o app não vê a tela: parar aqui é o certo quando o rival defendeu
        (Break::Missing, _) if stopped_to_confirm(steps, i, broke) => (
            "Parou antes de terminar",
            format!("Depois de {previous}, o {label} não veio. Se o rival defendeu, foi a decisão certa."),
            "Se o golpe acertou e você parou na dúvida, use a Confirmação no Treino: ela treina a decisão de terminar \
             ou segurar."
                .to_owned(),
        ),
        (Break::Missing, _) => (
            "Não veio",
            format!("Depois de {previous}, o comando do {label} não veio a tempo."),
            format!("Repita só a passagem de {previous} para {label} até ela sair sem pensar."),
        ),
        (Break::Motion, cause) => {
            let (did, improve) = motion(&step, label, button, previous, cause, side, &on);
            ("Movimento errado", did, improve)
        }
    }
}

/// O botão veio certo e a direção não.
fn motion(
    step: &Step,
    label: &str,
    button: &str,
    previous: &str,
    cause: Option<&Cause>,
    side: Option<Side>,
    on: &str,
) -> (String, String) {
    let sooner = |hold: char| format!("Comece a segurar {} assim que apertar {previous}", arrow(hold));
    match cause {
        Some(Cause::ShortCharge { hold, held, need }) => (
            format!("Você segurou {} por {held}f, e o {label} pede {need}f.", arrow(*hold)),
            format!("{}: a carga junta enquanto a animação roda.", sooner(*hold)),
        ),
        Some(Cause::NoCharge { hold, again }) => (
            if *again {
                format!("O {previous} gastou a carga, e o {label} saiu sem outra: faltou segurar {}.", arrow(*hold))
            } else {
                format!("Você apertou {button} sem ter segurado {} antes.", arrow(*hold))
            },
            format!("{}, sem esperar a animação acabar.", sooner(*hold)),
        ),
        Some(Cause::LostCharge) => (
            format!("Você soltou a carga e demorou a apertar {button}: ela se perdeu."),
            format!("Aperte {button} logo depois de soltar a direção da carga, quase junto."),
        ),
        Some(Cause::AfterCharge { missing }) => (
            format!("A carga estava certa, mas faltou {} antes de {button}{on}.", arrows(missing)),
            format!("Depois de soltar a carga, passe por {} antes de apertar {button}.", arrows(missing)),
        ),
        Some(Cause::RushBack) => (
            "Você apertou MP+MK segurando trás: assim o Drive Rush não sai.".to_owned(),
            "Solte o direcional para o neutro (•) ou toque → antes de apertar MP+MK.".to_owned(),
        ),
        Some(Cause::Overdrive { expected, got }) => (
            format!("Você apertou {} juntos, e saiu a versão OD no lugar da de {expected}.", names(got)),
            format!("Aperte só {expected}: assim o passo não gasta barra de Drive à toa."),
        ),
        Some(Cause::Motion { missing, motion }) => {
            (format!("O {button} saiu, mas faltou {} no movimento {}{on}.", arrows(missing), arrows(motion)), {
                let where_ =
                    side.map(|s| format!(" Repita do lado {}, que foi onde quebrou.", s.label())).unwrap_or_default();
                format!("Complete {} antes de apertar {button}.{where_}", arrows(motion))
            })
        }
        Some(Cause::Direction { expected, got }) => (
            format!(
                "Você apertou {button} em {}, e o {label} pede {}{on}.",
                arrows(&got.to_string()),
                arrows(expected)
            ),
            format!("Chegue em {} antes de apertar {button}.", arrows(expected)),
        ),
        Some(Cause::Standing { held }) => (
            format!("Você apertou {button} com {} segurado, e saiu outro golpe: o {label} é em pé.", arrow(*held)),
            format!("Solte o {} antes de apertar {button}.", arrow(*held)),
        ),
        Some(Cause::HalfSuper { motion, .. }) => (
            format!("O {button} saiu com só uma parte do movimento do {label}{on}: no jogo sai um especial."),
            if motion == "720" {
                format!("Dê os dois giros inteiros antes de apertar {button}.")
            } else {
                format!("Faça {} inteiro antes de apertar {button}.", arrows(motion))
            },
        ),
        Some(Cause::Missing(what)) => {
            (format!("O {button} saiu, mas sem a preparação do {label}{on}."), format!("{what}."))
        }
        Some(Cause::Tapped) => (
            format!("Você soltou {button} cedo demais{on}: o {label} é a versão segurada."),
            format!("Aperte {button} e continue segurando até o golpe carregado sair."),
        ),
        Some(Cause::Spin) => (
            format!("O giro do {label} não passou por todas as direções."),
            format!("Comece o giro durante a animação de {previous} e só aperte {button} no fim dele."),
        ),
        _ => (
            format!("O {button} saiu com o movimento errado{on}."),
            if step.motion.is_empty() {
                format!("Repita só a passagem de {previous} para {label}, devagar.")
            } else {
                format!("Complete {} antes de apertar {button}.", arrows(&step.motion))
            },
        ),
    }
}

/// Os momentos de uma luta, do mais antigo para o mais novo, com teto.
#[derive(Clone, Debug, PartialEq)]
pub struct FightLog {
    started_at: f64,
    moments: VecDeque<FightMoment>,
    total: Tally,
}

impl FightLog {
    pub fn new(started_at: f64) -> FightLog {
        FightLog { started_at, moments: VecDeque::new(), total: Tally::default() }
    }

    pub fn record(&mut self, steps: &[Step], attempt: &FightAttempt) {
        if self.moments.len() == MAX_MOMENTS {
            self.moments.pop_front();
        }
        self.moments.push_back(moment(steps, attempt, self.started_at));
        self.total.count(attempt.attempt.success);
    }

    pub fn moments(&self) -> impl ExactSizeIterator<Item = &FightMoment> + Clone {
        self.moments.iter()
    }

    /// A conta da luta inteira, com os momentos que já saíram da lista.
    pub fn total(&self) -> Tally {
        self.total
    }

    pub fn is_empty(&self) -> bool {
        self.moments.is_empty()
    }

    /// Momentos que não couberam.
    pub fn dropped(&self) -> usize {
        (self.total.attempts as usize).saturating_sub(self.moments.len())
    }
}

/// O erro que mais se repetiu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trouble {
    pub step: usize,
    pub broke: Break,
    pub times: usize,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FightSummary {
    pub attempts: usize,
    pub hits: usize,
    /// `None` se nada quebrou; no empate, o passo que vem antes no combo.
    pub worst: Option<Trouble>,
}

pub fn summarize_fight<'a>(steps: &[Step], moments: impl Iterator<Item = &'a FightMoment>) -> FightSummary {
    let (mut attempts, mut hits) = (0, 0);
    let mut errors: BTreeMap<(usize, u8), (Break, usize)> = BTreeMap::new();
    for m in moments {
        attempts += 1;
        hits += usize::from(m.success);
        if let Some((step, broke)) = m.failed_step.zip(m.broke).filter(|&(i, b)| !stopped_to_confirm(steps, i, b)) {
            errors.entry((step, broke as u8)).or_insert((broke, 0)).1 += 1;
        }
    }
    let wrong: usize = errors.values().map(|(_, n)| n).sum();
    // `max_by_key` fica com o último dos iguais: de trás para a frente, é o passo que vem antes
    let worst = errors.into_iter().rev().max_by_key(|(_, (_, times))| *times).map(|((step, _), (broke, times))| {
        let label = steps.get(step).map_or("", |s| s.label.as_str());
        let how = match broke {
            Break::Button => "saiu com o botão errado",
            Break::Motion => "saiu com o movimento errado",
            Break::Early => "veio cedo",
            Break::Late => "veio tarde",
            Break::Missing => "não veio",
        };
        let count = if wrong == 1 { "no único erro".to_owned() } else { format!("em {times} de {wrong} erros") };
        Trouble { step, broke, times, text: format!("O passo {} ({label}) {how} {count}.", step + 1) }
    });
    FightSummary { attempts, hits, worst }
}
