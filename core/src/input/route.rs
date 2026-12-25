//! O juiz do Tekken 8, do Guilty Gear -Strive-, do Granblue, do 2XKO e do BlazBlue: ordem, botões, direções, just frames,
//! Roman Cancel, botões juntos e comandos simples.
//!
//! O app não tem a tabela de frames destes jogos. Por isso ele não diz "cedo" nem "tarde" num golpe comum: só mede o
//! que os próprios comandos mostram, e o tempo entre os golpes só reprova quando o próximo claramente não veio.
use super::combo::Step;
use super::judge::{
    Attempt, Break, Cause, ON_THE_EDGE, Point, StepStatus, StepVerdict, Verdict, digit_matches, dir_at, dirs_between,
    spun, timeline,
};
use super::layout::Layout;
use super::log::{FRAME_MS, frames};
use super::recorder::SIMULTANEOUS_MS;
use super::tekken;
use super::types::{Button, Entry};

/// Os botões de um passo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Press {
    /// Estes, e nenhum outro: no Tekken 1+2 é outro golpe, e no Strive dois botões juntos também.
    Exactly(Vec<Button>),
    /// Três botões de ataque, sem o D.
    RomanCancel,
    /// Qualquer um destes, sozinho: o segundo e o terceiro golpe do Triple Attack do Granblue.
    AnyOf(Vec<Button>),
    /// Este botão com um ou mais destes: os Supers do 2XKO.
    With { main: Button, any: Vec<Button> },
    /// Todos estes, quase no mesmo instante: o Rapid Cancel do BlazBlue. Com `held`, vale ir segurando um de cada vez, e
    /// conta o que sobrou segurado do golpe anterior: é como o Overdrive sai.
    Together { buttons: Vec<Button>, held: bool },
}

/// O comando simples do Granblue: Skill e uma direção no lugar do movimento.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Simple {
    pub dirs: &'static [u8],
    pub buttons: Vec<Button>,
}

/// Como o lutador precisa estar no aperto.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stance {
    /// Dentro de uma sequência ou postura: qualquer direção serve.
    #[default]
    Any,
    /// Em pé: sem ↓ nem ↑.
    Standing,
    /// `ws`: levantando, com o ↓ já solto.
    Rising,
    /// `iws`: um toque agachado depois do golpe anterior, e o ↓ solto no aperto.
    Instant,
    /// `wr`: correndo, com → segurado.
    Running,
    /// `ss`: um toque para cima ou para baixo antes do botão.
    Sidestep,
    /// Num super pulo: ↓ e depois ↑ antes do botão.
    SuperJump,
}

/// Just frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exact {
    /// Contado do aperto anterior, em frames; `None` quando a wiki não dá um número que o app consiga medir.
    After(Option<(u32, u32)>),
    /// Contado de uma direção do movimento (a última é a 1): até quantos frames depois dela o botão vale.
    Motion { from_end: usize, max: Option<u32> },
}

/// O que o aperto de um passo precisa ter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Need {
    pub layout: Layout,
    pub press: Press,
    pub stance: Stance,
    /// A última direção do movimento está segurada no aperto (`df+2`).
    pub held: bool,
    /// → também muda o golpe (6P e 6H no Strive).
    pub neutral: bool,
    /// As únicas direções que valem no aperto, sem movimento antes; vazio quando quem confere é a postura e o movimento.
    pub dirs: Vec<u8>,
    /// O botão fica segurado: um toque curto dá outro golpe.
    pub hold: bool,
    /// O atalho da Rage Art vale por ele.
    pub rage: bool,
    /// O outro jeito de fazer o golpe, sem o movimento.
    pub simple: Option<Simple>,
    pub exact: Option<Exact>,
    /// Quanto o golpe seguinte pode demorar, em ms.
    pub wait: u32,
}

impl Default for Need {
    fn default() -> Self {
        Need {
            layout: Layout::Sf6,
            press: Press::Exactly(vec![]),
            stance: Stance::Any,
            held: false,
            neutral: false,
            dirs: vec![],
            hold: false,
            rage: false,
            simple: None,
            exact: None,
            wait: 0,
        }
    }
}

/// O just frame saiu na ordem certa, mas o app não tem como medir a janela.
pub(crate) const UNMEASURED: &str = "Just frame: confira no jogo se pegou";

/// Um movimento entre dois golpes (corrida, pulo, postura) leva este tempo a mais.
const MOVEMENT_MS: f64 = 1200.0;
/// `dl.`: atraso de propósito.
const DELAY_MS: f64 = 400.0;
/// Os três botões do Roman Cancel, com uma folga entre eles.
const TOGETHER_MS: f64 = 100.0;
/// O BlazBlue junta os botões apertados em até 3 frames (Dustloop, FAQ), com um de folga.
const CHORD_MS: f64 = 4.0 * FRAME_MS;
/// Quanto esperar pelo resto dos botões que vão sendo segurados.
const HELD_CHORD_MS: f64 = 600.0;
const DOUBLE_TAP_MS: f64 = 120.0;
const MOTION_MS_PER_DIGIT: f64 = 150.0;
const MOTION_MIN_MS: f64 = 250.0;
/// O Tekken guarda o comando por 8 frames: o golpe pode começar até isso depois do aperto (Wavu Wiki).
const TEKKEN_BUFFER: i64 = 8;
/// Menos que isto é um toque, e não um botão segurado. Quanto segurar muda de golpe para golpe, e o app não confere.
const TAP_MS: f64 = 8.0 * FRAME_MS;
/// O relógio do app e o do jogo não batem no mesmo instante.
const SLACK: i64 = 1;

/// O que o jogo aceita no lugar do movimento escrito. Os do Strive aparecem escritos assim nas próprias rotas da wiki.
fn alternatives(layout: Layout, motion: &str) -> &'static [&'static str] {
    match (layout, motion) {
        (Layout::Tekken, "6523") => &["653"],
        // a meia-volta que volta ao começo pode perder uma direção do meio; a meia-lua, nenhuma
        (Layout::Blazblue, "632146") => &["62146", "63146", "63246", "63216"],
        (Layout::Strive, "41236") => &["426"],
        (Layout::Strive, "63214") => &["624"],
        (Layout::Strive, "632146") => &["6246"],
        (Layout::Strive, "623") => &["323", "636"],
        _ => &[],
    }
}

/// No Tekken cada diagonal é outra direção; no Strive ↓ aceita as duas diagonais de baixo.
fn same_dir(layout: Layout, motion: &str, d: u8, digit: char) -> bool {
    if layout == Layout::Tekken { digit.to_digit(10) == Some(u32::from(d)) } else { digit_matches(motion, d, digit) }
}

/// No comando simples as diagonais valem pela direção reta: ↙ e ↘ são baixo.
fn on_side(want: u8, d: u8) -> bool {
    match want {
        2 => d <= 3,
        8 => d >= 7,
        5 => matches!(d, 5 | 8),
        _ => d == want,
    }
}

/// Quando cada direção do movimento chegou, na passagem mais recente por ele. `Err`: quantas vieram em ordem.
fn arrivals(layout: Layout, motion: &str, line: &[Point], from: f64, to: f64) -> Result<Vec<f64>, usize> {
    let digits: Vec<char> = motion.chars().collect();
    let first = line.partition_point(|p| p.t <= from).saturating_sub(1);
    let last = line.partition_point(|p| p.t <= to);
    let seen = &line[first..last];
    let mut times = Vec::new();
    for p in seen.iter().rev() {
        let Some(at) = digits.len().checked_sub(times.len() + 1) else { break };
        if same_dir(layout, motion, p.dir, digits[at]) {
            times.push(p.t);
        }
    }
    if times.len() == digits.len() {
        times.reverse();
        return Ok(times);
    }
    let matched = seen.iter().fold(0, |n, p| {
        let next = digits.get(n).is_some_and(|&digit| same_dir(layout, motion, p.dir, digit));
        n + usize::from(next)
    });
    Err(matched)
}

/// O passo saiu neste aperto.
struct Met {
    used: usize,
    hint: Option<&'static str>,
}

enum Outcome {
    Met(Met),
    /// Ainda pode chegar outro botão do mesmo aperto.
    Wait,
    No {
        why: Cause,
        broke: Break,
        closeness: usize,
    },
}

/// O que veio antes do aperto em julgamento.
#[derive(Clone, Copy)]
struct Before {
    /// O último aperto que valeu; `None` quando o passo abre a tentativa.
    last: Option<f64>,
    /// Até quando o movimento já foi gasto em outro golpe.
    spent: f64,
    /// O golpe anterior abriu a tentativa: ninguém o segurou no buffer.
    fresh: bool,
}

fn is_attack(b: &Button) -> bool {
    matches!(b, Button::LP | Button::LK | Button::MP | Button::HP)
}

fn same_buttons(want: &[Button], press: &[Button]) -> bool {
    press.len() == want.len() && want.iter().all(|b| press.contains(b))
}

/// O comando simples deste passo, quando foram os botões dele que chegaram.
fn simple_pressed<'a>(need: &'a Need, press: &[Button]) -> Option<&'a Simple> {
    need.simple.as_ref().filter(|s| same_buttons(&s.buttons, press))
}

fn buttons_match(need: &Need, press: &[Button]) -> bool {
    if simple_pressed(need, press).is_some() {
        return true;
    }
    match &need.press {
        Press::Exactly(want) => same_buttons(want, press) || (need.rage && press == [Button::HP]),
        Press::AnyOf(any) => press.len() == 1 && any.contains(&press[0]),
        Press::With { main, any } => {
            press.len() >= 2 && press.contains(main) && press.iter().all(|b| b == main || any.contains(b))
        }
        Press::RomanCancel => press.len() >= 3 && press.iter().all(is_attack),
        Press::Together { buttons, .. } => same_buttons(buttons, press),
    }
}

/// Quantos apertos seguidos formam o Roman Cancel. `Err(true)`: ainda pode completar.
fn roman_cancel(presses: &[&Entry], now: Option<f64>) -> Result<usize, bool> {
    let mut held: Vec<Button> = Vec::new();
    for (n, p) in presses.iter().enumerate() {
        if p.t - presses[0].t > TOGETHER_MS || !p.press.iter().all(is_attack) {
            return Err(false);
        }
        held.extend(p.press.iter().filter(|b| !held.contains(b)).copied().collect::<Vec<_>>());
        if held.len() >= 3 {
            return Ok(n + 1);
        }
    }
    Err(now.is_some_and(|now| now - presses[0].t <= TOGETHER_MS + SIMULTANEOUS_MS))
}

/// Quantos apertos a partir do `k` juntam os botões. `Err(true)`: ainda pode completar.
fn together(want: &[Button], held: bool, all: &[&Entry], k: usize, now: Option<f64>) -> Result<usize, bool> {
    let start = all[k].t;
    let window = if held { HELD_CHORD_MS } else { CHORD_MS };
    let down_at = |p: &Entry, b: &Button, t: f64| !p.up.iter().any(|(own, up)| own == b && *up < t);
    // quais entradas ainda seguram algum dos botões
    let first = if held { 0 } else { k };
    for (n, p) in all.iter().enumerate().skip(k) {
        if p.t - start > window || !p.press.iter().all(|b| want.contains(b)) {
            return Err(false);
        }
        let down = |b: &Button| all[first..=n].iter().any(|own| own.press.contains(b) && down_at(own, b, p.t));
        if want.iter().all(down) {
            // mais um botão colado neste é outra ação: A+B+C e o D vira Overdrive
            let more = all.get(n + 1).is_some_and(|next| next.t - start <= CHORD_MS);
            return if more && !held { Err(false) } else { Ok(n + 1 - k) };
        }
    }
    Err(now.is_some_and(|now| now - start <= window + SIMULTANEOUS_MS))
}

fn standing(need: &Need, line: &[Point], t: f64) -> Option<Cause> {
    let dir = dir_at(line, t);
    let released = |held| Some(Cause::Standing { held });
    match (need.stance, dir) {
        (Stance::Standing | Stance::Rising | Stance::Instant, 1..=3) => released('2'),
        (Stance::Standing, 7..=9) => released('8'),
        (Stance::Standing, 6) if need.neutral => released('6'),
        (Stance::Running, d) if d != 6 => Some(Cause::Direction { expected: "6".to_owned(), got: d }),
        _ => None,
    }
}

/// Nenhuma das direções do golpe estava segurada no aperto (`5S1` com →).
fn off_dirs(need: &Need, line: &[Point], t: f64) -> Option<Cause> {
    let got = dir_at(line, t);
    // o botão e a direção do mesmo frame podem chegar em qualquer ordem
    if need.dirs.is_empty() || [got, dir_at(line, t + FRAME_MS)].iter().any(|d| need.dirs.contains(d)) {
        return None;
    }
    let held = match got {
        1..=3 => '2',
        7..=9 => '8',
        4 => '4',
        _ => '6',
    };
    Some(match need.dirs[0] {
        5 => Cause::Standing { held },
        own => Cause::Direction { expected: own.to_string(), got },
    })
}

/// ↓ e depois ↑ desde o golpe anterior.
fn super_jumped(line: &[Point], before: Before, t: f64) -> bool {
    let seen = dirs_between(line, before.last.unwrap_or(t - MOVEMENT_MS), t);
    let down = seen.iter().position(|d| (1..=3).contains(d));
    down.is_some_and(|i| seen[i..].iter().any(|d| (7..=9).contains(d)))
}

/// Um toque nestas direções entre o golpe anterior e o aperto.
fn tapped(dirs: &[u8], line: &[Point], before: Before, t: f64) -> bool {
    dirs_between(line, before.last.unwrap_or(f64::NEG_INFINITY).max(t - 600.0), t).iter().any(|d| dirs.contains(d))
}

/// Em que ponto o movimento falhou, ou quando chegou cada direção.
fn motion_met(step: &Step, need: &Need, line: &[Point], t: f64, before: Before) -> Result<Vec<f64>, (Cause, usize)> {
    // "[4]6": o app confere a ordem; quanto segurar, nenhuma das wikis diz
    let motion: String = step.motion.chars().filter(char::is_ascii_digit).collect();
    if motion.is_empty() {
        return Ok(vec![]);
    }
    if matches!(motion.as_str(), "360" | "720") {
        let done = spun(&motion, line, before.spent, t);
        return if done { Ok(vec![t]) } else { Err((Cause::Spin, 0)) };
    }
    let layout = need.layout;
    // o botão e a direção do mesmo frame podem chegar em qualquer ordem
    let at = if need.held { t + FRAME_MS } else { t };
    let last = motion.chars().last().unwrap_or('5');
    let now = [t, at].map(|t| dir_at(line, t));
    let there = now.iter().any(|&d| same_dir(layout, &motion, d, last));
    if motion.len() == 1 {
        // `b+3,f~2`: a direção veio antes do botão e já pode estar solta
        let since = before.last.unwrap_or(f64::NEG_INFINITY).max(t - MOTION_MIN_MS * 2.0);
        let passed = || dirs_between(line, since, t).iter().any(|&d| same_dir(layout, &motion, d, last));
        let loose = layout == Layout::Tekken && !need.held;
        return if there || (loose && passed()) {
            Ok(vec![t])
        } else {
            Err((Cause::Direction { expected: motion, got: now[0] }, 0))
        };
    }
    let window = MOTION_MIN_MS.max(motion.len() as f64 * MOTION_MS_PER_DIGIT);
    let from = before.spent.max(t - window);
    let written = arrivals(layout, &motion, line, from, at);
    let times = written.or_else(|n| {
        // o crouch dash da Nina, do Feng e de outros é uma meia-lua
        let quarter: &[&str] = if step.label.contains("CD.") { &["236"] } else { &[] };
        let others = alternatives(layout, &motion).iter().chain(quarter);
        others.into_iter().find_map(|alt| arrivals(layout, alt, line, from, at).ok()).ok_or(n)
    });
    match times {
        Ok(_) if need.held && !there => {
            Err((Cause::Direction { expected: last.to_string(), got: now[0] }, motion.len()))
        }
        Ok(times) => Ok(times),
        Err(0) if step.motion.starts_with('[') => {
            let hold = motion.chars().next().unwrap_or('4');
            Err((Cause::NoCharge { hold, again: false }, 0))
        }
        Err(n) => {
            let missing = motion.chars().nth(n).map(String::from).unwrap_or_default();
            Err((Cause::Motion { missing, motion }, n))
        }
    }
}

/// `Ok` com o aviso a mostrar, ou por quantos frames errou.
fn exact_met(exact: Exact, t: f64, arrivals: &[f64], before: Before) -> Result<Option<&'static str>, i64> {
    match exact {
        Exact::After(None) | Exact::Motion { max: None, .. } => Ok(Some(UNMEASURED)),
        Exact::Motion { from_end, max: Some(max) } => {
            let Some(from) = arrivals.len().checked_sub(from_end).map(|i| arrivals[i]) else { return Ok(None) };
            let off = frames(t - from) - i64::from(max);
            if off > SLACK { Err(off) } else { Ok(None) }
        }
        Exact::After(Some((lo, hi))) => {
            let Some(last) = before.last else { return Ok(None) };
            let gap = frames(t - last);
            let (lo, hi) = (i64::from(lo), i64::from(hi));
            // guardado no buffer, o golpe anterior começa depois do aperto, e a janela anda com ele
            let buffer = if before.fresh { 0 } else { TEKKEN_BUFFER };
            if gap < lo - SLACK {
                Err(gap - lo)
            } else if gap > hi + buffer + SLACK {
                Err(gap - hi - buffer)
            } else {
                Ok((gap > hi + SLACK).then_some(ON_THE_EDGE))
            }
        }
    }
}

/// O passo saiu no aperto `k`?
fn meets(
    step: &Step,
    need: &Need,
    all: &[&Entry],
    k: usize,
    line: &[Point],
    before: Before,
    now: Option<f64>,
) -> Outcome {
    let presses = &all[k..];
    let press = presses[0];
    let no = |why, broke| Outcome::No { why, broke, closeness: 0 };
    let wrong = |expected: &str| {
        no(Cause::Other { expected: expected.to_owned(), got: need.layout.names(&press.press) }, Break::Button)
    };
    if need.press == Press::RomanCancel {
        return match roman_cancel(presses, now) {
            Ok(used) => Outcome::Met(Met { used, hint: None }),
            Err(true) => Outcome::Wait,
            Err(false) => wrong("três botões juntos, sem o D"),
        };
    }
    if let Press::Together { buttons, held } = &need.press {
        return match together(buttons, *held, all, k, now) {
            Ok(used) => Outcome::Met(Met { used, hint: None }),
            Err(true) => Outcome::Wait,
            Err(false) => wrong(&step.buttons),
        };
    }
    if !buttons_match(need, &press.press) {
        return wrong(&step.buttons);
    }
    let met = |hint| Outcome::Met(Met { used: 1, hint });
    if need.rage && press.press == [Button::HP] {
        return met(None);
    }
    let t = press.t;
    if let Some(simple) = simple_pressed(need, &press.press) {
        // o botão e a direção do mesmo frame podem chegar em qualquer ordem
        let now = [t, t + FRAME_MS].map(|t| dir_at(line, t));
        let there = now.iter().any(|&d| simple.dirs.iter().any(|&s| on_side(s, d)));
        let expected = simple.dirs.iter().map(u8::to_string).collect::<Vec<_>>().join(" ou ");
        return if there { met(None) } else { no(Cause::Direction { expected, got: now[0] }, Break::Motion) };
    }
    if let Some(why) = off_dirs(need, line, t).or_else(|| standing(need, line, t)) {
        return no(why, Break::Motion);
    }
    if need.stance == Stance::Instant && !tapped(&[1, 2, 3], line, before, t) {
        return no(Cause::Missing("Toque ↙ ou ↓ e solte antes do botão".to_owned()), Break::Motion);
    }
    if need.stance == Stance::Sidestep && !tapped(&[1, 2, 3, 7, 8, 9], line, before, t) {
        return no(Cause::Missing("Faltou o passo lateral: toque ↑ ou ↓ antes do botão".to_owned()), Break::Motion);
    }
    if need.stance == Stance::SuperJump && !super_jumped(line, before, t) {
        return no(Cause::Missing("Faltou o super pulo: ↓ e depois ↑ antes do golpe".to_owned()), Break::Motion);
    }
    if need.hold {
        match press.up.iter().map(|(_, up)| up - t).reduce(f64::min) {
            Some(held) if held < TAP_MS => return no(Cause::Tapped, Break::Motion),
            None if now.is_some_and(|now| now - t < TAP_MS) => return Outcome::Wait,
            _ => {}
        }
    }
    if !need.dirs.is_empty() {
        return met(None);
    }
    let times = match motion_met(step, need, line, t, before) {
        Ok(times) => times,
        Err((why, closeness)) => return Outcome::No { why, broke: Break::Motion, closeness },
    };
    match need.exact.map(|exact| exact_met(exact, t, &times, before)) {
        Some(Err(off)) => no(Cause::JustFrame { off }, if off < 0 { Break::Early } else { Break::Late }),
        Some(Ok(hint)) => met(hint),
        None => met(None),
    }
}

/// Quanto o passo `i` pode demorar, contando do último aperto lido.
fn time_limit(steps: &[Step], i: usize) -> f64 {
    let previous = steps[..i].iter().rposition(|s| s.need.is_some());
    let movements = previous.map_or(0, |p| i - p - 1);
    let wait = match steps[i].need.as_ref().map(|n| n.layout) {
        Some(Layout::Tekken) if movements == 0 => tekken::limit(steps[i].link),
        _ => previous.and_then(|p| steps[p].need.as_ref()).map_or(0, |n| n.wait),
    };
    let delay = if steps[i].label.contains("dl.") { DELAY_MS } else { 0.0 };
    f64::from(wait) + movements as f64 * MOVEMENT_MS + delay
}

fn is_hit(need: &Need) -> usize {
    usize::from(!matches!(need.press, Press::RomanCancel | Press::Together { .. }))
}

struct Failure {
    why: Cause,
    broke: Break,
    at: f64,
    closeness: usize,
}

/// Avalia as tentativas do histórico, como [`super::judge::judge`] faz com o Street Fighter 6.
pub fn judge(steps: &[Step], entries: &[Entry], now: Option<f64>) -> Verdict {
    let need_of = |i: usize| steps[i].need.as_ref();
    let Some((first, opening)) = (0..steps.len()).find_map(|i| Some((i, need_of(i)?))) else {
        return Verdict { done: true, ..Verdict::blank(steps.len(), StepStatus::Skip) };
    };
    let mut verdict = Verdict::blank(steps.len(), StepStatus::Pending);
    let line = timeline(entries);
    let mut presses: Vec<&Entry> = entries.iter().filter(|e| !e.press.is_empty()).collect();
    let read = presses.len();
    if let Some(now) = now {
        presses.retain(|e| now - e.t > SIMULTANEOUS_MS);
    }
    let unsettled = presses.len() < read;

    let mut finished: Vec<Attempt> = Vec::new();
    let mut causes: Vec<Option<Cause>> = Vec::new();
    let mut restarted_after: Option<String> = None;
    // o movimento já gasto vale de uma tentativa para a outra
    let mut spent = f64::NEG_INFINITY;
    let mut k = 0;
    while k < presses.len() {
        let started_at = presses[k].t;
        let mut result: Vec<StepVerdict> = (0..steps.len())
            .map(|i| StepVerdict::of(if i < first { StepStatus::Skip } else { StepStatus::Pending }))
            .collect();
        let start = |k: usize, spent: f64| {
            let before = Before { last: None, spent, fresh: false };
            meets(&steps[first], opening, &presses, k, &line, before, now)
        };
        let opened = match start(k, spent) {
            Outcome::Met(met) => met,
            Outcome::Wait => break,
            Outcome::No { broke: Break::Button, .. } => {
                k += 1;
                continue;
            }
            // botão certo com o comando errado conta como tentativa
            Outcome::No { why, broke, closeness } => {
                result[first] = StepVerdict::fail(&why);
                causes.push(Some(why));
                finished.push(Attempt {
                    started_at,
                    ended_at: started_at,
                    failed_step: Some(first),
                    broke: Some(broke),
                    closeness,
                    ..Attempt::default()
                });
                verdict = Verdict {
                    steps: result,
                    done: true,
                    started_at: Some(started_at),
                    ..Verdict::blank(steps.len(), StepStatus::Skip)
                };
                k += 1;
                continue;
            }
        };
        result[first] = StepVerdict { hint: opened.hint, ..StepVerdict::of(StepStatus::Ok) };
        let previous_break = restarted_after.take();
        if steps[first].is_special() {
            spent = started_at;
        }
        k += opened.used;
        let mut hits = is_hit(opening);
        let mut last = started_at;
        let mut previous = first;
        let mut i = first + 1;
        let mut failure: Option<Failure> = None;
        // o último aperto que não serviu depois de um passo que o app não vê
        let mut swallowed: Option<Cause> = None;
        while i < steps.len() {
            let step = &steps[i];
            let Some(need) = &step.need else {
                result[i] = StepVerdict::of(StepStatus::Skip);
                i += 1;
                continue;
            };
            let deadline = last + time_limit(steps, i);
            let missing = |swallowed: &mut Option<Cause>, slow: Cause| {
                let why = swallowed.take().unwrap_or(slow);
                Failure { why, broke: Break::Missing, at: deadline, closeness: 0 }
            };
            let Some(press) = presses.get(k) else {
                if !unsettled && now.is_some_and(|now| now > deadline) {
                    failure = Some(missing(&mut swallowed, Cause::NeverCame));
                }
                break;
            };
            if press.t > deadline {
                let ms = (press.t - last).round() as i64;
                failure = Some(missing(&mut swallowed, Cause::TooSlow { ms }));
                break;
            }
            let before = Before { last: Some(last), spent, fresh: previous == first };
            let (why, broke, closeness) = match meets(step, need, &presses, k, &line, before, now) {
                Outcome::Wait => {
                    k = presses.len();
                    break;
                }
                Outcome::Met(met) => {
                    let gap = Some(press.t - last);
                    result[i] = StepVerdict { gap, hint: met.hint, ..StepVerdict::of(StepStatus::Ok) };
                    last = press.t;
                    previous = i;
                    hits += is_hit(need);
                    if step.is_special() {
                        spent = press.t;
                    }
                    swallowed = None;
                    k += met.used;
                    i += 1;
                    continue;
                }
                Outcome::No { why, broke, closeness } => (why, broke, closeness),
            };
            // repetição rápida do botão anterior
            let again = broke == Break::Button
                && press.t - last <= DOUBLE_TAP_MS
                && need_of(previous).is_some_and(|n| buttons_match(n, &press.press));
            // depois de um movimento que o app não vê, procura o golpe certo dentro do tempo
            let unseen = i - previous > 1;
            let reopens = matches!(start(k, spent), Outcome::Met(_));
            if again || (unseen && !reopens) {
                if !again {
                    swallowed = Some(why);
                }
                k += 1;
                continue;
            }
            // o aperto que quebrou o combo já pode abrir a tentativa seguinte
            if reopens {
                restarted_after = Some(why.to_string());
            } else {
                k += 1;
            }
            failure = Some(Failure { why, broke, at: press.t, closeness });
            break;
        }
        let success = failure.is_none() && i == steps.len();
        let done = success || failure.is_some();
        if done {
            let edge = |(i, s): (usize, &StepVerdict)| Some((i, s.hint.filter(|&h| h == ON_THE_EDGE)?));
            finished.push(Attempt {
                started_at,
                ended_at: failure.as_ref().map_or(last, |f| f.at),
                success,
                failed_step: failure.as_ref().map(|_| i),
                hits,
                broke: failure.as_ref().map(|f| f.broke),
                closeness: failure.as_ref().map_or(0, |f| f.closeness),
                off: None,
                edge: result.iter().enumerate().find_map(edge),
            });
            causes.push(failure.as_ref().map(|f| f.why.clone()));
        }
        if let Some(f) = &failure {
            result[i] = StepVerdict::fail(&f.why);
        }
        verdict = Verdict {
            steps: result,
            done,
            success,
            started_at: Some(started_at),
            hits,
            restarted_after: previous_break,
            ..Verdict::blank(0, StepStatus::Skip)
        };
    }
    verdict.finished = finished;
    verdict.causes = causes;
    verdict
}
