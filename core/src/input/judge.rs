use std::fmt;

use super::combo::{Link, Loosely, Step, is_super_motion, missing_super};
use super::log::{FRAME_MS, frames};
use super::recorder::SIMULTANEOUS_MS;
use super::sim::{Doubt, Fate, Sim};
use super::types::{Button, Entry};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepStatus {
    Pending,
    Ok,
    Fail,
    Skip,
}

impl StepStatus {
    pub fn id(self) -> &'static str {
        match self {
            StepStatus::Pending => "pending",
            StepStatus::Ok => "ok",
            StepStatus::Fail => "fail",
            StepStatus::Skip => "skip",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StepVerdict {
    pub status: StepStatus,
    pub reason: Option<String>,
    /// Num passo certo, os ms desde o golpe verificado anterior.
    pub gap: Option<f64>,
    /// Num passo certo, algo que talvez o jogo não aceite.
    pub hint: Option<&'static str>,
}

impl StepVerdict {
    pub(crate) fn of(status: StepStatus) -> Self {
        StepVerdict { status, reason: None, gap: None, hint: None }
    }
    pub(crate) fn fail(cause: &Cause) -> Self {
        StepVerdict { reason: Some(cause.to_string()), ..StepVerdict::of(StepStatus::Fail) }
    }
}

/// Por que uma tentativa quebrou.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Break {
    /// Veio outro botão.
    Button,
    /// Botão certo com o movimento errado.
    Motion,
    /// Golpe certo, antes de o jogo aceitar.
    Early,
    /// Golpe certo, fora do tempo.
    Late,
    /// O golpe não veio.
    Missing,
}

/// O que deu errado num passo, com os números que explicam. O texto (`Display`) é o que o Treino mostra.
#[derive(Clone, Debug, PartialEq)]
pub enum Cause {
    /// Veio outro botão.
    Button { expected: String, got: Vec<Button> },
    /// O mesmo no Tekken e no Strive, com os nomes dos botões do jogo.
    Other { expected: String, got: String },
    /// Just frame fora da janela: quantos frames faltaram (negativo) ou passaram.
    JustFrame { off: i64 },
    /// Dois botões da mesma família: o jogo solta a versão OD.
    Overdrive { expected: String, got: Vec<Button> },
    /// Faltou uma direção do movimento.
    Motion { missing: String, motion: String },
    /// A direção segurada no aperto era outra.
    Direction { expected: String, got: u8 },
    /// Golpe em pé apertado com ↓ ou ↑ segurado.
    Standing { held: char },
    /// O golpe pede o botão segurado, e veio um toque.
    Tapped,
    /// Giro sem passar por todas as direções.
    Spin,
    /// Não segurou a direção da carga; `again` quando a carga já tinha sido gasta no golpe anterior.
    NoCharge { hold: char, again: bool },
    /// Soltou a carga e demorou a apertar.
    LostCharge,
    /// Segurou menos frames do que o golpe pede.
    ShortCharge { hold: char, held: i64, need: u32 },
    /// A carga estava certa, mas o resto do movimento não veio.
    AfterCharge { missing: String },
    /// Quantos frames antes da hora: o jogo ignora o aperto.
    Early(i64),
    /// Quantos frames depois: o golpe sai, mas o rival já se defende.
    TooLate(i64),
    /// O golpe anterior ainda não acabou, sem dar para dizer quanto faltava.
    Busy,
    /// O golpe com espera (`dl.`) saiu direto.
    Rushed,
    /// Quantos frames depois de o rival, que tinha caído, se levantar.
    GotUp(i64),
    /// Quantos frames depois de o golpe anterior parar de aceitar cancelamento.
    Closed(i64),
    /// Drive Rush com trás segurado.
    RushBack,
    /// O próximo golpe não veio.
    NeverCame,
    /// O próximo golpe veio muito depois.
    TooSlow { ms: i64 },
    /// O botão do Super com só uma parte do movimento: no jogo sai um especial.
    HalfSuper { label: String, motion: String },
    /// Faltou o Super, o golpe no ar, o Drive Rush ou o Drive Impact.
    Missing(String),
}

impl fmt::Display for Cause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Cause::Button { expected, got } => {
                write!(f, "Botão errado: esperado {expected}, veio {}.", names(got))
            }
            Cause::Other { expected, got } => write!(f, "Botão errado: esperado {expected}, veio {got}."),
            Cause::JustFrame { off } => {
                write!(f, "Just frame: saiu {}f {}", off.abs(), if *off < 0 { "cedo" } else { "tarde" })
            }
            Cause::Overdrive { expected, got } => write!(f, "Saiu a versão OD ({}): aperte só {expected}.", names(got)),
            Cause::Motion { missing, motion } => {
                write!(f, "Faltou {} no movimento {}.", arrows(missing), arrows(motion))
            }
            Cause::Direction { expected, got } => {
                write!(f, "Direção errada: esperado {}, veio {}.", arrows(expected), arrows(&got.to_string()))
            }
            Cause::Standing { held } => write!(f, "Esse golpe é em pé: solte o {}.", arrow(*held)),
            Cause::Tapped => f.write_str("Segure o botão: um toque curto dá outro golpe."),
            Cause::Spin => f.write_str("Giro incompleto: passe por todas as direções."),
            Cause::NoCharge { hold, again: false } => write!(f, "Faltou a carga: segure {}.", arrow(*hold)),
            Cause::NoCharge { hold, again: true } => {
                write!(f, "Faltou a carga: segure {} de novo depois do golpe anterior.", arrow(*hold))
            }
            Cause::LostCharge => f.write_str("Carga perdida: aperte o botão logo depois de soltar."),
            Cause::ShortCharge { hold, held, need } => {
                write!(f, "Carga curta em {}: {held} de {need} frames.", arrow(*hold))
            }
            Cause::AfterCharge { missing } => write!(f, "Faltou {} depois da carga.", arrows(missing)),
            Cause::Early(n) => write!(f, "Cedo: {n}f antes, o jogo ignora"),
            Cause::TooLate(n) => write!(f, "Tarde: {n}f depois, não pega mais"),
            Cause::Busy => f.write_str("Cedo: o golpe anterior ainda não acabou"),
            Cause::Rushed => f.write_str("Cedo: espere um pouco antes deste golpe"),
            Cause::GotUp(n) => write!(f, "Tarde: {n}f depois, o rival já levantou"),
            Cause::Closed(n) => write!(f, "Tarde: {n}f depois, não cancela"),
            Cause::RushBack => f.write_str("Trás segurado: o Drive Rush não sai."),
            Cause::NeverCame => f.write_str("Demorou demais: o próximo golpe não veio."),
            Cause::TooSlow { ms } => write!(f, "Demorou demais entre os golpes ({ms} ms)."),
            Cause::HalfSuper { label, motion } => {
                let missing = missing_super(label);
                if motion == "720" {
                    write!(f, "{missing}: faça dois giros inteiros")
                } else {
                    write!(f, "{missing}: faça {} inteiro", arrows(motion))
                }
            }
            Cause::Missing(what) => f.write_str(what),
        }
    }
}

/// "LP+MP".
pub(crate) fn names(buttons: &[Button]) -> String {
    buttons.iter().map(|b| b.id()).collect::<Vec<_>>().join("+")
}

/// Uma tentativa que já terminou.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Attempt {
    pub started_at: f64,
    /// Quando o último golpe saiu, ou quando ela quebrou.
    pub ended_at: f64,
    pub success: bool,
    /// O passo em que ela quebrou.
    pub failed_step: Option<usize>,
    /// Golpes que saíram certos; Drive Rush não é golpe.
    pub hits: usize,
    pub broke: Option<Break>,
    /// Quantas direções do movimento que quebrou saíram certas: separa um lado da tela do outro.
    pub closeness: usize,
    /// Quando foi só o tempo que falhou: os ms entre o golpe anterior e este aperto.
    pub off: Option<f64>,
    /// O primeiro passo que saiu com um porém (na beirada, ou Drive Rush com baixo segurado).
    pub edge: Option<(usize, &'static str)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    pub steps: Vec<StepVerdict>,
    pub done: bool,
    pub success: bool,
    /// Momento do primeiro golpe da tentativa avaliada (para contar acertos).
    pub started_at: Option<f64>,
    /// Golpes certos da tentativa avaliada.
    pub hits: usize,
    /// Todas as tentativas terminadas do histórico, da mais antiga para a mais nova.
    pub finished: Vec<Attempt>,
    /// O que quebrou cada tentativa de `finished`, na mesma ordem; `None` nas que saíram.
    pub causes: Vec<Option<Cause>>,
    /// Quando o aperto que quebrou a tentativa anterior já abriu esta: o motivo da quebra.
    pub restarted_after: Option<String>,
}

impl Verdict {
    pub(crate) fn blank(steps: usize, status: StepStatus) -> Verdict {
        Verdict {
            steps: vec![StepVerdict::of(status); steps],
            done: false,
            success: false,
            started_at: None,
            hits: 0,
            finished: vec![],
            causes: vec![],
            restarted_after: None,
        }
    }
}

/// Tempo para o próximo golpe depois de um normal.
pub const NEXT_HIT_MS: f64 = 900.0;
/// Depois de um especial, que tem animação mais longa.
const AFTER_SPECIAL_MS: f64 = 1500.0;
/// Folga depois que um golpe lento acaba.
const AFTER_SLOW_MS: f64 = 400.0;
/// Depois de um pulo ou golpe aéreo: o lutador ainda precisa cair.
const AFTER_AIR_MS: f64 = 1600.0;
/// Depois do Drive Impact: o rival bate na parede e desaba.
const AFTER_IMPACT_MS: f64 = 3000.0;
/// Depois de um Super: a cinemática para o jogo.
const AFTER_SUPER_MS: f64 = 9000.0;
/// O golpe atrasado de propósito (`dl.`) ganha esta folga.
const DELAY_MS: f64 = 400.0;
/// O relógio do app e o do jogo não batem no mesmo instante: um frame de folga nas medidas da carga.
const FRAME_SLACK: f64 = 1.0;
/// Até quando antes do botão um pulo conta para o golpe no ar.
const JUMP_MS: f64 = 60.0 * FRAME_MS;
/// Os dois toques para a frente de uma corrida.
const DASH_MS: f64 = 250.0;
/// Botões da mesma mecânica apertados com uma folga entre eles.
const PAIR_MS: f64 = 100.0;
const MOTION_MS_PER_DIGIT: f64 = 150.0;
const MOTION_MIN_MS: f64 = 250.0;
/// Quanto antes do botão o movimento de um Super pode começar.
const SUPER_MS: f64 = 900.0;
const SPIN_MS: f64 = 600.0;
/// Do ↓ solto ao ↘ de um Super. O jogo dá 9 frames, segundo a nota oficial de 27/09/2023; os outros são folga.
const SUPER_DOWN_MS: f64 = 12.0 * FRAME_MS;

pub(crate) fn arrow(digit: char) -> char {
    match digit {
        '1' => '↙',
        '2' => '↓',
        '3' => '↘',
        '4' => '←',
        '5' => '•',
        '6' => '→',
        '7' => '↖',
        '8' => '↑',
        '9' => '↗',
        other => other,
    }
}

pub(crate) fn arrows(digits: &str) -> String {
    digits.chars().map(arrow).collect()
}

const PUNCHES: [Button; 3] = [Button::LP, Button::MP, Button::HP];
const KICKS: [Button; 3] = [Button::LK, Button::MK, Button::HK];

/// Pares que o jogo lê como mecânica: agarrão, Drive Parry e Drive Impact.
const SYSTEM_PAIRS: [[Button; 2]; 3] = [[Button::LP, Button::LK], [Button::MP, Button::MK], [Button::HP, Button::HK]];

fn has_pair(press: &[Button], pair: &[Button]) -> bool {
    pair.iter().all(|b| press.contains(b))
}

fn buttons_match(req: &str, press: &[Button]) -> bool {
    let generic = (1..=3).contains(&req.len()) && (req.bytes().all(|b| b == b'P') || req.bytes().all(|b| b == b'K'));
    if generic {
        let pool = if req.starts_with('P') { PUNCHES } else { KICKS };
        return press.iter().filter(|b| pool.contains(b)).count() >= req.len();
    }
    let Some(button) = Button::from_id(req) else { return false };
    if !press.contains(&button) {
        return false;
    }
    // LP+LK é agarrão, não LP: o jogo não sai com o golpe pedido
    !SYSTEM_PAIRS.iter().any(|pair| pair.contains(&button) && has_pair(press, pair))
}

#[derive(Clone, Copy)]
pub(crate) struct Point {
    pub(crate) t: f64,
    pub(crate) dir: u8,
}

pub(crate) fn timeline(entries: &[Entry]) -> Vec<Point> {
    let mut out = vec![Point { t: f64::NEG_INFINITY, dir: 5 }];
    for e in entries {
        if e.dir != out[out.len() - 1].dir {
            out.push(Point { t: e.t, dir: e.dir });
        }
    }
    out
}

pub(crate) fn dir_at(line: &[Point], t: f64) -> u8 {
    // o primeiro ponto fica antes de tudo, então só um `t` que não é número não acha nenhum
    line.partition_point(|p| p.t <= t).checked_sub(1).map_or(5, |i| line[i].dir)
}

/// Direções vistas entre `from` e `to`, incluindo a que estava segurada em `from`.
pub(crate) fn dirs_between(line: &[Point], from: f64, to: f64) -> Vec<u8> {
    let after = line.partition_point(|p| p.t <= from);
    let end = line.partition_point(|p| p.t <= to).max(after);
    std::iter::once(dir_at(line, from)).chain(line[after..end].iter().map(|p| p.dir)).collect()
}

fn single(digit: char) -> Option<&'static [u8]> {
    match digit {
        '2' => Some(&[1, 2, 3]),
        '8' => Some(&[7, 8, 9]),
        _ => None,
    }
}

/// Atalhos que o jogo aceita além do movimento escrito.
fn shortcuts(motion: &str) -> &'static [&'static str] {
    match motion {
        "623" => &["323", "636"],
        "421" => &["121", "414"],
        _ => &[],
    }
}

fn digit_value(c: char) -> u8 {
    c.to_digit(10).map_or(0, |d| d as u8)
}

/// Em movimentos sem dígito repetido, ↓ aceita ↙/↘ e ↑ aceita ↖/↗ (no teclado, 6,3,6,3 é um Shoryuken).
/// Movimentos como 22 continuam exatos.
pub(crate) fn digit_matches(motion: &str, d: u8, digit: char) -> bool {
    let mut seen: u16 = 0;
    let lenient = motion.bytes().all(|b| {
        if b.is_ascii_digit() {
            let bit = 1u16 << (b - b'0');
            if seen & bit != 0 {
                return false;
            }
            seen |= bit;
        }
        true
    });
    match single(digit) {
        Some(ok) if lenient => ok.contains(&d),
        _ => d == digit_value(digit),
    }
}

/// Quantos dígitos de `motion` aparecem em ordem em `dirs`.
fn contains_in_order(dirs: &[u8], motion: &str) -> usize {
    let digits: Vec<char> = motion.chars().collect();
    let mut i = 0;
    for &d in dirs {
        if i < digits.len() && digit_matches(motion, d, digits[i]) {
            i += 1;
        }
    }
    i
}

/// As direções que valem como carga para trás ou para baixo.
fn hold_dirs(hold: char) -> Vec<u8> {
    match single(hold) {
        Some(s) => s.to_vec(),
        None if hold == '4' => vec![1, 4, 7],
        None => vec![digit_value(hold)],
    }
}

/// Golpe de carga: segurou o bastante, soltou há pouco e terminou o movimento?
fn check_charge(step: &Step, press: &Entry, line: &[Point], since: Option<(f64, &str)>) -> Option<Cause> {
    let (hold, rest) = charge_parts(&step.motion)?;
    let (plain, overdrive) = step.charge?;
    let timing = if press.press.len() > 1 { overdrive } else { plain };
    let t = press.t;
    let hold_set = hold_dirs(hold);
    let mut end: Option<f64> = None;
    let mut start = 0.0;
    for i in (0..line.len()).rev() {
        let p = line[i];
        if p.t > t {
            continue;
        }
        if hold_set.contains(&p.dir) {
            if end.is_none() {
                end = Some(if i + 1 < line.len() { line[i + 1].t.min(t) } else { t });
            }
            start = p.t;
        } else if end.is_some() {
            break;
        }
    }
    let Some(end) = end else { return Some(Cause::NoCharge { hold, again: false }) };
    if since.is_some_and(|(at, prev)| prev == step.motion && end <= at) {
        return Some(Cause::NoCharge { hold, again: true });
    }
    if t - end > (f64::from(timing.keep) + FRAME_SLACK) * FRAME_MS {
        return Some(Cause::LostCharge);
    }
    if end - start < (f64::from(timing.hold) - FRAME_SLACK) * FRAME_MS {
        return Some(Cause::ShortCharge { hold, held: frames(end - start), need: timing.hold });
    }
    let after = dirs_between(line, end, t);
    (contains_in_order(&after, rest) != rest.chars().count()).then(|| Cause::AfterCharge { missing: rest.to_owned() })
}

/// O giro (`360`) ou os dois (`720`) passaram pelas quatro direções retas desde `floor`?
pub(crate) fn spun(motion: &str, line: &[Point], floor: f64, t: f64) -> bool {
    let (window, need) = if motion == "360" { (SPIN_MS, 1) } else { (SPIN_MS * 2.0, 2) };
    let mut seen = [0u32; 10];
    for d in dirs_between(line, floor.max(t - window), t) {
        let covers: &[usize] = match d {
            1 => &[2, 4],
            2 => &[2],
            3 => &[2, 6],
            4 => &[4],
            6 => &[6],
            7 => &[4, 8],
            8 => &[8],
            9 => &[6, 8],
            _ => &[],
        };
        for &c in covers {
            seen[c] += 1;
        }
    }
    [2, 4, 6, 8].iter().all(|&c| seen[c] >= need)
}

/// Devolve None se o movimento está certo, ou o motivo do erro.
fn check_motion(motion: &str, line: &[Point], t: f64, since: Option<(f64, &str)>) -> Option<Cause> {
    let floor = since.map_or(f64::NEG_INFINITY, |(at, _)| at);
    if motion.is_empty() {
        return None;
    }
    if motion == "5" {
        return match dir_at(line, t) {
            1..=3 => Some(Cause::Standing { held: '2' }),
            7..=9 => Some(Cause::Standing { held: '8' }),
            _ => None,
        };
    }

    if motion == "360" || motion == "720" {
        return (!spun(motion, line, floor, t)).then_some(Cause::Spin);
    }

    if motion.chars().count() == 1 {
        let digit = motion.chars().next().unwrap_or('5');
        let now = dir_at(line, t);
        let ok = match single(digit) {
            Some(s) => s.contains(&now),
            None => now == digit_value(digit),
        };
        return (!ok).then(|| Cause::Direction { expected: motion.to_owned(), got: now });
    }

    let len = motion.chars().count();
    let window = MOTION_MIN_MS.max(len as f64 * MOTION_MS_PER_DIGIT);
    let seen = dirs_between(line, floor.max(t - window), t);
    let matched = contains_in_order(&seen, motion);
    if matched == len {
        return None;
    }
    if shortcuts(motion).iter().any(|alt| contains_in_order(&seen, alt) == alt.len()) {
        return None;
    }
    let missing = motion.chars().nth(matched).map(String::from).unwrap_or_default();
    Some(Cause::Motion { missing, motion: motion.to_owned() })
}

/// `[d]resto`, ex.: "[4]6" → ('4', "6").
fn charge_parts(motion: &str) -> Option<(char, &str)> {
    let b = motion.as_bytes();
    let ok =
        b.len() >= 4 && b[0] == b'[' && b[1].is_ascii_digit() && b[2] == b']' && b[3..].iter().all(u8::is_ascii_digit);
    ok.then(|| (b[1] as char, &motion[3..]))
}

/// Quanto a animação de um passo segura o seguinte.
fn time_after(s: &Step) -> f64 {
    let named_super = s.label.starts_with("SA") || s.label == "CA";
    match &s.loosely {
        Some(Loosely::Super(_)) => AFTER_SUPER_MS,
        Some(Loosely::DriveImpact) => AFTER_IMPACT_MS,
        Some(Loosely::Air { .. }) => AFTER_AIR_MS,
        Some(Loosely::DriveRush) => NEXT_HIT_MS,
        None if named_super => AFTER_SUPER_MS,
        None if matches!(s.label.as_str(), "7" | "8" | "9") => AFTER_AIR_MS,
        // o "P" ou "KK" sozinho é a continuação de um especial
        None if s.verifiable && (s.is_special() || Button::from_id(&s.buttons).is_none()) => AFTER_SPECIAL_MS,
        None => NEXT_HIT_MS,
    }
}

/// Quanto o passo `i` pode demorar, contando do último golpe lido.
fn time_limit(steps: &[Step], i: usize) -> f64 {
    let mut limit = NEXT_HIT_MS;
    for s in steps[..i].iter().rev() {
        limit = limit.max(time_after(s));
        if s.verifiable {
            break;
        }
    }
    // golpe lento: o jogo só aceita o seguinte quando ele acaba
    if let Some(over) = steps[i].after {
        limit = limit.max(f64::from(over) * FRAME_MS + AFTER_SLOW_MS);
    }
    // pular leva tempo antes de o golpe sair
    if matches!(steps[i].loosely, Some(Loosely::Air { .. })) {
        limit = limit.max(AFTER_AIR_MS);
    }
    if steps[i].label.contains("dl.") { limit + DELAY_MS } else { limit }
}

/// O que o jogador lê quando só o tempo falhou.
fn mistimed(fate: Fate) -> Option<(Cause, Break)> {
    match fate {
        Fate::Comes { .. } => None,
        Fate::Dropped(f) => Some((Cause::Early(f), Break::Early)),
        Fate::Busy => Some((Cause::Busy, Break::Early)),
        Fate::Rushed => Some((Cause::Rushed, Break::Early)),
        Fate::GotUp(f) => Some((Cause::GotUp(f), Break::Late)),
        Fate::Late(f) => Some((Cause::TooLate(f), Break::Late)),
        Fate::Closed(f) => Some((Cause::Closed(f), Break::Late)),
    }
}

/// O botão veio com um movimento de especial nos últimos instantes: não foi um esbarrão.
fn meant(line: &[Point], t: f64) -> bool {
    let dirs = dirs_between(line, t - MOTION_MIN_MS, t);
    ["236", "214", "623", "421", "22", "46", "28"].iter().any(|m| contains_in_order(&dirs, m) == m.len())
}

/// O motivo sem a explicação, para caber na linha da janela compacta.
pub fn short_reason(why: &str) -> &str {
    const FITS: usize = 32;
    let why = why.trim_end_matches('.');
    if why.chars().count() <= FITS { why } else { why.split_once(": ").map_or(why, |(head, _)| head) }
}

/// Quantas direções do movimento saíram em ordem, pulando as que faltaram.
fn closeness(step: &Step, line: &[Point], t: f64, since: Option<(f64, &str)>) -> usize {
    let motion: Vec<char> = step.motion.chars().filter(char::is_ascii_digit).collect();
    let window = MOTION_MIN_MS.max(motion.len() as f64 * MOTION_MS_PER_DIGIT);
    let floor = since.map_or(f64::NEG_INFINITY, |(at, _)| at);
    // maior subsequência comum entre o que foi feito e o que era pedido
    let mut best = vec![0; motion.len() + 1];
    for dir in dirs_between(line, floor.max(t - window), t) {
        let mut diagonal = 0;
        for (i, &digit) in motion.iter().enumerate() {
            let above = best[i + 1];
            best[i + 1] = if dir == digit_value(digit) { diagonal + 1 } else { above.max(best[i]) };
            diagonal = above;
        }
    }
    best[motion.len()]
}

/// Ao menos uma meia-lua (ou meio giro) do Super: já dá para ver que era ele.
fn half_super(motion: &str, dirs: &[u8]) -> bool {
    if motion == "720" {
        return [2, 4, 6, 8].iter().filter(|&d| dirs.contains(d)).count() >= 3;
    }
    let part = if motion.starts_with('[') { &motion[motion.len() - 2..] } else { &motion[..motion.len().min(3)] };
    contains_in_order(dirs, part) == part.len()
}

/// Do início do movimento de um Super até o botão. Pode começar antes do golpe anterior (236 2MK 36K) e aproveitar o
/// movimento do especial que ele cancela (236P 236K), mas não o de outro Super.
fn super_from(t: f64, since: Option<(f64, &str)>) -> f64 {
    // o Super escrito pelo nome não traz movimento
    let spent = since.filter(|(_, motion)| motion.is_empty() || is_super_motion(motion));
    spent.map_or(f64::NEG_INFINITY, |(at, _)| at).max(t - SUPER_MS)
}

/// Dois quartos de círculo para `side` (6 ou 4), com os atalhos do jogo: qualquer das duas meias-luas pode perder uma
/// direção (23626, 26236, 23236).
fn double_quarter(line: &[Point], from: f64, t: f64, side: u8) -> bool {
    let (diagonal, behind) = if side == 6 { (3, 1) } else { (1, 3) };
    let start = line.partition_point(|p| p.t <= from).saturating_sub(1);
    let seen = &line[start..line.partition_point(|p| p.t <= t).max(start)];
    let next = |after: usize, ok: &dyn Fn(u8) -> bool| (after + 1..seen.len()).find(|&i| ok(seen[i].dir));
    // quanto tempo depois de soltar o ↓ a direção seguinte veio
    let in_time = |down: usize, side: usize| seen[side].t - seen[down + 1].t <= SUPER_DOWN_MS;
    let to_side = |d: u8| d == diagonal || d == side;
    (0..seen.len()).filter(|&i| seen[i].dir == 2 || seen[i].dir == behind).any(|first| {
        let Some(turn) = next(first, &to_side).filter(|&n| in_time(first, n)) else { return false };
        (turn + 1..seen.len()).filter(|&i| seen[i].dir == 2 || seen[i].dir == diagonal).any(|second| {
            next(second, &to_side).is_some_and(|n| in_time(second, n))
                && next(second, &|d| d == side).is_some_and(|end| seen[first..=end].iter().any(|p| p.dir == diagonal))
        })
    })
}

/// Super de carga, como `[4]646`: por que não saiu. A carga pode ter começado muito antes (o jogo a guarda por mais
/// tempo que a do especial, e a do especial cancelado também vale).
fn check_kept_charge(hold: char, rest: &str, need: u32, line: &[Point], from: f64, t: f64) -> Option<Cause> {
    let set = hold_dirs(hold);
    let rest: Vec<u8> = rest.chars().map(digit_value).collect();
    let matches = |d: u8, digit: u8| match digit {
        4 => [1, 4, 7].contains(&d),
        6 => [3, 6, 9].contains(&d),
        _ => d == digit,
    };
    let end = line.partition_point(|p| p.t <= t);
    let mut held = None;
    let mut i = 0;
    while i < end {
        if !set.contains(&line[i].dir) {
            i += 1;
            continue;
        }
        let start = line[i].t;
        while i < end && set.contains(&line[i].dir) {
            i += 1;
        }
        let released = line.get(i).map_or(t, |p| p.t.min(t));
        if released < from {
            continue;
        }
        let mut left = rest.iter();
        let mut wanted = left.next();
        for p in &line[i.min(end)..end] {
            if wanted.is_some_and(|&digit| matches(p.dir, digit)) {
                wanted = left.next();
            }
        }
        if wanted.is_none() {
            held = Some(held.map_or(released - start, |longest: f64| longest.max(released - start)));
        }
    }
    let Some(held) = held else {
        return Some(Cause::AfterCharge { missing: rest.iter().map(u8::to_string).collect() });
    };
    (held < (f64::from(need) - FRAME_SLACK) * FRAME_MS).then(|| Cause::ShortCharge { hold, held: frames(held), need })
}

/// Dois giros: o jogo aceita menos que os oito pontos, então seis bastam, desde que passe pelos quatro lados.
fn double_spin(dirs: &[u8]) -> bool {
    let cardinals = dirs.iter().filter(|d| [2, 4, 6, 8].contains(*d)).count();
    cardinals >= 6 && [2, 4, 6, 8].iter().all(|d| dirs.contains(d))
}

/// Por que o movimento do Super não valeu; `None` quando valeu.
fn check_super(step: &Step, motion: &str, line: &[Point], t: f64, since: Option<(f64, &str)>) -> Option<Cause> {
    let from = super_from(t, since);
    let whole = |ok: bool| (!ok).then(|| Cause::HalfSuper { label: step.label.clone(), motion: motion.to_owned() });
    if let Some((hold, rest)) = charge_parts(motion) {
        let need = step.super_charge.unwrap_or_default();
        return match check_kept_charge(hold, rest, need, line, from, t) {
            Some(Cause::AfterCharge { .. }) => whole(false),
            other => other,
        };
    }
    match motion {
        "236236" => whole(double_quarter(line, from, t, 6)),
        "214214" => whole(double_quarter(line, from, t, 4)),
        "720" => whole(double_spin(&dirs_between(line, from.max(t - SPIN_MS * 2.0), t))),
        _ => check_motion(motion, line, t, since),
    }
}

/// O aperto veio com o movimento do Super, mas no botão errado: foi uma tentativa dele, não um combo novo.
fn tried_super(kind: &Loosely, press: &Entry, line: &[Point], from: f64) -> bool {
    let Loosely::Super(commands) = kind else { return false };
    let dirs = dirs_between(line, from.max(press.t - SUPER_MS), press.t);
    commands.iter().any(|(motion, _)| half_super(motion, &dirs))
}

/// O botão certo com o movimento incompleto: o jogador precisa saber o que faltou, e não só que o golpe não veio.
fn almost(kind: &Loosely, step: &Step, press: &Entry, line: &[Point], since: Option<(f64, &str)>) -> Option<Cause> {
    match kind {
        Loosely::Super(commands) => {
            let dirs = dirs_between(line, super_from(press.t, since), press.t);
            let (motion, _) = commands
                .iter()
                .find(|(motion, buttons)| buttons_match(buttons, &press.press) && half_super(motion, &dirs))?;
            check_super(step, motion, line, press.t, since)
        }
        Loosely::Air { airborne }
            if buttons_match(&step.buttons, &press.press) && in_the_air(*airborne, press, line) =>
        {
            check_air_motion(step, press, line, since)
        }
        _ => None,
    }
}

fn in_the_air(airborne: bool, press: &Entry, line: &[Point]) -> bool {
    airborne || dirs_between(line, press.t - JUMP_MS, press.t).iter().any(|d| (7..=9).contains(d))
}

/// O movimento de um golpe no ar. Uma direção só aceita as diagonais dela: no pulo, ↖ e ↙ ainda são para trás.
fn check_air_motion(step: &Step, press: &Entry, line: &[Point], since: Option<(f64, &str)>) -> Option<Cause> {
    // com o SA2 do Blanka, o golpe de carga no ar sai sem carga: só as direções contam
    if let Some((hold, rest)) = charge_parts(&step.motion) {
        return check_kept_charge(hold, rest, 0, line, press.t - SUPER_MS, press.t);
    }
    let now = dir_at(line, press.t);
    let diagonal = match step.motion.as_str() {
        "4" => [1, 4, 7].contains(&now),
        "6" => [3, 6, 9].contains(&now),
        // soltar o direcional no pulo ou não: é o mesmo golpe
        "5" => true,
        _ => false,
    };
    if diagonal { None } else { check_motion(&step.motion, line, press.t, since) }
}

/// Quando a corrida para a frente (6, solta, 6) terminou, depois de `from`.
fn dash_after(line: &[Point], from: f64) -> Option<f64> {
    let forward: Vec<usize> = (0..line.len()).filter(|&i| line[i].t > from && line[i].dir == 6).collect();
    forward
        .windows(2)
        .find(|w| line[w[1]].t - line[w[0]].t <= DASH_MS && line[w[0] + 1..w[1]].iter().all(|p| p.dir == 5))
        .map(|w| line[w[1]].t)
}

/// Os dois botões de uma mecânica, juntos ou com uma folga pequena. Devolve quantos apertos foram usados.
fn pressed_pair(presses: &[&Entry], pair: [Button; 2]) -> Option<usize> {
    let first = presses.first()?;
    if has_pair(&first.press, &pair) {
        return Some(1);
    }
    let second = presses.get(1)?;
    let split = second.t - first.t <= PAIR_MS
        && pair.iter().any(|b| first.press.contains(b))
        && pair.iter().all(|b| first.press.contains(b) || second.press.contains(b));
    split.then_some(2)
}

/// Cortar um golpe em Drive Rush pede neutro ou frente: com trás segurado, o jogo não aceita.
fn rushes_back(step: &Step, line: &[Point], t: f64) -> bool {
    cuts_into_rush(step) && matches!(dir_at(line, t), 1 | 4 | 7)
}

/// Drive Rush que corta um golpe, e não o que sai do Parry.
fn cuts_into_rush(step: &Step) -> bool {
    step.loosely == Some(Loosely::DriveRush) && (step.link == Link::Cancel || step.label == "DRC")
}

pub(crate) const ON_THE_EDGE: &str = "No limite: no jogo pode não sair";
pub(crate) const FALLING: &str = "Rival caindo: no jogo pode não pegar";
pub(crate) const RUSH_DOWN: &str = "Baixo segurado: no jogo pode não sair";

/// O passo procurado com folga sai neste aperto? Devolve quantos apertos ele usou.
fn loosely_met(
    kind: &Loosely,
    step: &Step,
    presses: &[&Entry],
    line: &[Point],
    since: Option<(f64, &str)>,
) -> Option<usize> {
    let press = presses.first()?;
    match kind {
        Loosely::DriveRush => {
            pressed_pair(presses, [Button::MP, Button::MK]).filter(|_| !rushes_back(step, line, press.t))
        }
        Loosely::DriveImpact => pressed_pair(presses, [Button::HP, Button::HK]),
        Loosely::Air { airborne } => {
            let met = buttons_match(&step.buttons, &press.press)
                && in_the_air(*airborne, press, line)
                && check_air_motion(step, press, line, since).is_none();
            met.then_some(1)
        }
        Loosely::Super(commands) => {
            let met = commands.iter().any(|(motion, buttons)| {
                buttons_match(buttons, &press.press) && check_super(step, motion, line, press.t, since).is_none()
            });
            met.then_some(1)
        }
    }
}

/// O especial de um botão só feito com dois da mesma família: o jogo solta a versão OD.
fn overdrive_instead(step: &Step, press: &[Button]) -> Option<Cause> {
    let button = Button::from_id(&step.buttons).filter(|_| step.is_special())?;
    let pool = if PUNCHES.contains(&button) { PUNCHES } else { KICKS };
    let got: Vec<Button> = press.iter().copied().filter(|b| pool.contains(b)).collect();
    (got.len() > 1).then(|| Cause::Overdrive { expected: step.buttons.clone(), got })
}

/// `since`: o aperto do especial anterior e o movimento dele. O que veio antes já foi gasto nele.
fn evaluate(step: &Step, press: &Entry, line: &[Point], since: Option<(f64, &str)>) -> Option<Cause> {
    if !buttons_match(&step.buttons, &press.press) {
        return Some(Cause::Button { expected: step.buttons.clone(), got: press.press.clone() });
    }
    overdrive_instead(step, &press.press).or_else(|| {
        if step.charge.is_some() {
            check_charge(step, press, line, since)
        } else {
            check_motion(&step.motion, line, press.t, since)
        }
    })
}

/// O aperto abre uma tentativa? Devolve quantos apertos ela usou, ou o motivo de não abrir.
fn opens(step: &Step, presses: &[&Entry], line: &[Point], since: Option<(f64, &str)>) -> Result<usize, Cause> {
    match &step.loosely {
        Some(kind) => {
            loosely_met(kind, step, presses, line, since).ok_or_else(|| Cause::Missing(kind.missing(&step.label)))
        }
        None => evaluate(step, presses[0], line, since).map_or(Ok(1), Err),
    }
}

/// Há mais apertos deste mesmo botão, até `until`, do que golpes seguidos que o pedem?
fn to_spare(steps: &[Step], presses: &[&Entry], until: f64) -> bool {
    let asked = steps.iter().take_while(|s| s.buttons == steps[0].buttons).count();
    let same = |p: &&&Entry| p.press.len() == 1 && p.press == presses[0].press && p.t <= until;
    presses.iter().take_while(same).count() > asked
}

/// Drive Rush não conta como golpe.
fn hits_of(step: &Step) -> usize {
    usize::from(!matches!(step.loosely, Some(Loosely::DriveRush)))
}

/// O movimento deste passo já foi gasto nele: o próximo precisa de um novo.
fn spends_motion(step: &Step) -> bool {
    step.is_special() || matches!(step.loosely, Some(Loosely::Super(_)))
}

/// Onde uma tentativa quebrou.
struct Failure {
    why: Cause,
    broke: Break,
    at: f64,
    closeness: usize,
    off: Option<f64>,
}

impl Failure {
    fn new(why: Cause, broke: Break, at: f64) -> Failure {
        Failure { why, broke, at, closeness: 0, off: None }
    }
}

/// Um aperto que não valeu, guardado para explicar se o golpe não vier depois.
struct Swallowed {
    why: Cause,
    broke: Break,
    off: Option<f64>,
}

impl Swallowed {
    fn failure(self, at: f64) -> Failure {
        Failure { off: self.off, ..Failure::new(self.why, self.broke, at) }
    }
}

/// Avalia a tentativa mais recente do combo a partir do histórico de inputs.
/// Com `now`, o último aperto só é julgado quando já não pode mais ganhar um segundo botão
/// ([`SIMULTANEOUS_MS`]): no teclado, os dois botões de um PP nunca chegam juntos.
///
/// Os passos dos outros jogos vão para o juiz deles, que não conhece os tempos do jogo.
pub fn judge(steps: &[Step], entries: &[Entry], now: Option<f64>) -> Verdict {
    if steps.iter().any(|s| s.need.is_some()) {
        return super::route::judge(steps, entries, now);
    }
    let blank = |status| Verdict::blank(steps.len(), status);
    let Some(first) = steps.iter().position(|s| s.verifiable) else {
        return Verdict { done: true, ..blank(StepStatus::Skip) };
    };
    let mut verdict = blank(StepStatus::Pending);

    let line = timeline(entries);
    let mut presses: Vec<&Entry> = entries.iter().filter(|e| !e.press.is_empty()).collect();
    let read = presses.len();
    if let Some(now) = now {
        presses.retain(|e| now - e.t > SIMULTANEOUS_MS);
    }
    let unsettled = presses.len() < read;
    let expired = |at: f64| !unsettled && now.is_some_and(|now| now > at);

    let mut finished: Vec<Attempt> = Vec::new();
    let mut causes: Vec<Option<Cause>> = Vec::new();
    let mut restarted_after: Option<String> = None;
    // o último especial que saiu: vale de uma tentativa para a outra, porque o movimento já foi gasto
    let mut since: Option<(f64, &str)> = None;
    let mut k = 0;
    while k < presses.len() {
        let opening = &steps[first];
        let started_at = presses[k].t;
        let mut result: Vec<StepVerdict> = (0..steps.len())
            .map(|i| StepVerdict::of(if i < first { StepStatus::Skip } else { StepStatus::Pending }))
            .collect();
        // Uma tentativa começa num aperto que acerta o primeiro passo verificável.
        let used = match opens(opening, &presses[k..], &line, since) {
            Ok(used) => used,
            Err(why) => {
                // Botão certo com movimento errado conta como tentativa falha; outros apertos são ignorados.
                if opening.loosely.is_none() && buttons_match(&opening.buttons, &presses[k].press) {
                    result[first] = StepVerdict::fail(&why);
                    causes.push(Some(why));
                    finished.push(Attempt {
                        started_at,
                        ended_at: started_at,
                        failed_step: Some(first),
                        broke: Some(Break::Motion),
                        closeness: closeness(opening, &line, started_at, since),
                        ..Attempt::default()
                    });
                    verdict =
                        Verdict { steps: result, done: true, started_at: Some(started_at), ..blank(StepStatus::Skip) };
                }
                k += 1;
                continue;
            }
        };
        result[first] = StepVerdict::of(StepStatus::Ok);
        let previous_break = restarted_after.take();
        if spends_motion(opening) {
            since = Some((started_at, opening.motion.as_str()));
        }
        let mut hits = hits_of(opening);
        let mut last_ok = started_at;
        let mut last_t = started_at;
        let mut i = first + 1;
        k += used;
        let mut failure: Option<Failure> = None;
        // O último aperto que o jogo não atenderia, ou que veio depois de um passo não verificado.
        let mut swallowed: Option<Swallowed> = None;
        let mut sim = Sim::open(steps, first, started_at);
        let mut drive_seen = false;
        let mut hint = None;
        let mut prev_press: Option<(usize, f64)> = opening.loosely.is_none().then_some((first, started_at));
        const DOUBLE_TAP_MS: f64 = 120.0;
        // mais rápido que isto o mesmo dedo não aperta de novo: é o botão que repicou
        const BOUNCE_MS: f64 = 65.0;
        while i < steps.len() {
            let step = &steps[i];
            if !step.verifiable {
                result[i] = StepVerdict::of(StepStatus::Skip);
                i += 1;
                continue;
            }
            let limit = time_limit(steps, i);
            let deadline = sim.deadline(steps, i).map_or(last_t + limit, |end| end.min(last_t + limit));
            let mut fate = Fate::Comes { doubt: None };
            let t;
            if let Some(kind) = &step.loosely {
                // procura o comando certo dentro do tempo; o que não serve é ignorado, nunca reprovado
                let near = presses[k..].iter().take_while(|p| p.t - last_t <= limit).count();
                let mut found = (k..k + near).find_map(|n| {
                    let used = loosely_met(kind, step, &presses[n..], &line, since)?;
                    let at = presses[n].t;
                    let fate = sim.fate(steps, i, at);
                    if let Some((why, broke)) = mistimed(fate).filter(|_| fate.ignored()) {
                        swallowed.get_or_insert(Swallowed { why, broke, off: Some(at - last_ok) });
                        return None;
                    }
                    Some((at, n + used))
                });
                // o Drive Rush também sai correndo: dois toques para a frente
                if *kind == Loosely::DriveRush
                    && let Some(at) = dash_after(&line, last_t).filter(|at| at - last_t <= limit)
                    && found.is_none_or(|(pressed, _)| at < pressed)
                {
                    found = Some((at, k + presses[k..].iter().take_while(|p| p.t <= at).count()));
                } else if let Some((at, _)) = found {
                    hint = (cuts_into_rush(step) && matches!(dir_at(&line, at), 2 | 3)).then_some(RUSH_DOWN);
                }
                let Some((at, next)) = found else {
                    if k + near == presses.len() && !expired(deadline) {
                        k = presses.len();
                        break;
                    }
                    let back = |n: usize| {
                        rushes_back(step, &line, presses[n].t)
                            && pressed_pair(&presses[n..], [Button::MP, Button::MK]).is_some()
                    };
                    let failed = if (k..k + near).any(back) {
                        Failure::new(Cause::RushBack, Break::Motion, deadline)
                    } else if let Some(early) = swallowed.take() {
                        early.failure(deadline)
                    } else if let Some(why) = (k..k + near).find_map(|n| almost(kind, step, presses[n], &line, since)) {
                        Failure::new(why, Break::Motion, deadline)
                    } else {
                        Failure::new(Cause::Missing(kind.missing(&step.label)), Break::Missing, deadline)
                    };
                    // quem desistiu e recomeçou já abriu outra tentativa nesse meio-tempo
                    let restart = |&n: &usize| {
                        !tried_super(kind, presses[n], &line, last_t)
                            && opens(opening, &presses[n..], &line, since).is_ok()
                    };
                    match (k..k + near).find(restart) {
                        Some(n) => {
                            k = n;
                            restarted_after = Some(failed.why.to_string());
                        }
                        None => k += near,
                    }
                    failure = Some(failed);
                    break;
                };
                k = next;
                fate = sim.fate(steps, i, at);
                if let Some((why, broke)) = mistimed(fate) {
                    failure = Some(Failure { off: Some(at - last_ok), ..Failure::new(why, broke, at) });
                    break;
                }
                prev_press = None;
                drive_seen = false;
                t = at;
            } else {
                if k >= presses.len() {
                    if expired(deadline) {
                        failure = Some(swallowed.take().map_or_else(
                            || Failure::new(Cause::NeverCame, Break::Missing, deadline),
                            |s| s.failure(deadline),
                        ));
                    }
                    break;
                }
                let press = presses[k];
                let gap = press.t - last_t;
                if gap > limit {
                    let slow = || Cause::TooSlow { ms: gap.round() as i64 };
                    failure = Some(
                        swallowed
                            .take()
                            .map_or_else(|| Failure::new(slow(), Break::Missing, deadline), |s| s.failure(deadline)),
                    );
                    break;
                }
                let before = &steps[i - 1];
                // Double-tap / plink: ignora repetição rápida do mesmo botão do passo anterior se o próximo for diferente
                if let Some((prev_i, prev_t)) = prev_press
                    && before.verifiable
                    && press.t - prev_t <= DOUBLE_TAP_MS
                    && steps[prev_i].buttons != step.buttons
                    && buttons_match(&steps[prev_i].buttons, &press.press)
                    && !buttons_match(&step.buttons, &press.press)
                {
                    k += 1;
                    continue;
                }
                // o mesmo botão de novo, e ainda há aperto dele de sobra para os golpes que o pedem
                if let Some((prev_i, prev_t)) = prev_press
                    && press.t - prev_t <= BOUNCE_MS
                    && steps[prev_i].buttons == step.buttons
                    && to_spare(&steps[i..], &presses[k..], last_t + limit)
                {
                    k += 1;
                    continue;
                }
                // quem corre com dois toques ainda pode apertar MP+MK: não é o golpe seguinte
                if before.loosely == Some(Loosely::DriveRush)
                    && !drive_seen
                    && let Some(used) = pressed_pair(&presses[k..], [Button::MP, Button::MK])
                {
                    drive_seen = true;
                    k += used;
                    continue;
                }
                let right_button = buttons_match(&step.buttons, &press.press);
                let mut problem = evaluate(step, press, &line, since)
                    .map(|why| (why, if right_button { Break::Motion } else { Break::Button }));
                // depois de um passo que o app não vê: engole o que não encaixa, guardando o motivo
                if let Some((why, _)) = &problem
                    && !before.verifiable
                {
                    swallowed = Some(Swallowed { why: why.clone(), broke: Break::Missing, off: None });
                    last_t = press.t;
                    k += 1;
                    continue;
                }
                let mut off = None;
                match &problem {
                    None => {
                        fate = sim.fate(steps, i, press.t);
                        problem = mistimed(fate);
                        off = Some(press.t - last_ok);
                    }
                    // esbarrou num botão enquanto o golpe anterior ainda corria: no jogo não sai nada
                    Some((why, Break::Button))
                        if press.press.len() == 1 && sim.ignores(steps, i, press.t) && !meant(&line, press.t) =>
                    {
                        swallowed.get_or_insert(Swallowed { why: why.clone(), broke: Break::Button, off: None });
                        k += 1;
                        continue;
                    }
                    // passado o tempo, um botão qualquer não é erro de botão: o golpe é que não veio
                    Some((_, Break::Button)) if press.t > deadline => {
                        problem = Some((Cause::NeverCame, Break::Missing));
                    }
                    Some(_) => {}
                }
                // cedo demais, o jogo ignora o aperto: ainda dá para apertar de novo na hora certa
                if let Some((why, Break::Early)) = problem.take_if(|_| fate.ignored()) {
                    // os botões do golpe seguinte também trazem este: fica o aperto que era mesmo dele
                    if press.press.len() == 1 || swallowed.as_ref().is_none_or(|s| s.broke != Break::Early) {
                        swallowed = Some(Swallowed { why, broke: Break::Early, off });
                    }
                    k += 1;
                    continue;
                }
                if let Some((mut why, mut broke)) = problem {
                    if (matches!(broke, Break::Button | Break::Missing) || !step.is_special())
                        && let Some(early) = swallowed.take_if(|s| s.broke == Break::Early)
                    {
                        (why, broke, off) = (early.why, early.broke, early.off);
                    }
                    // o aperto que quebrou o combo já pode ser o primeiro golpe da próxima tentativa
                    if opens(opening, &presses[k..], &line, since).is_ok() {
                        restarted_after = Some(why.to_string());
                    } else {
                        k += 1;
                    }
                    let closeness = closeness(step, &line, press.t, since);
                    failure = Some(Failure { closeness, off, ..Failure::new(why, broke, press.t) });
                    break;
                }
                k += 1;
                prev_press = Some((i, press.t));
                t = press.t;
            }
            if let Fate::Comes { doubt: Some(doubt) } = fate {
                hint.get_or_insert(match doubt {
                    Doubt::Edge => ON_THE_EDGE,
                    Doubt::Falling => FALLING,
                });
            }
            sim = sim.next(steps, i, t);
            result[i] = StepVerdict { gap: Some(t - last_ok), hint: hint.take(), ..StepVerdict::of(StepStatus::Ok) };
            last_t = t;
            last_ok = t;
            hits += hits_of(step);
            if spends_motion(step) {
                since = Some((t, step.motion.as_str()));
            }
            swallowed = None;
            if step.loosely != Some(Loosely::DriveRush) {
                drive_seen = false;
            }
            i += 1;
        }
        let success = failure.is_none() && i == steps.len();
        let done = success || failure.is_some();
        if done {
            causes.push(failure.as_ref().map(|f| f.why.clone()));
            finished.push(Attempt {
                started_at,
                ended_at: failure.as_ref().map_or(last_t, |f| f.at),
                success,
                failed_step: failure.as_ref().map(|_| i),
                hits,
                broke: failure.as_ref().map(|f| f.broke),
                closeness: failure.as_ref().map_or(0, |f| f.closeness),
                off: failure.as_ref().and_then(|f| f.off),
                edge: result.iter().enumerate().find_map(|(i, s)| Some((i, s.hint?))),
            });
        }
        if let Some(f) = failure {
            result[i] = StepVerdict::fail(&f.why);
        }
        verdict = Verdict {
            steps: result,
            done,
            success,
            started_at: Some(started_at),
            hits,
            finished: vec![],
            causes: vec![],
            restarted_after: previous_break,
        };
    }
    verdict.finished = finished;
    verdict.causes = causes;
    verdict
}
