use super::combo::Step;
use super::recorder::SIMULTANEOUS_MS;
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
}

impl StepVerdict {
    fn of(status: StepStatus) -> Self {
        StepVerdict { status, reason: None, gap: None }
    }
    fn fail(reason: String) -> Self {
        StepVerdict { status: StepStatus::Fail, reason: Some(reason), gap: None }
    }
}

/// Uma tentativa que já terminou.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Attempt {
    pub started_at: f64,
    pub success: bool,
    /// O passo em que ela quebrou.
    pub failed_step: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    pub steps: Vec<StepVerdict>,
    pub done: bool,
    pub success: bool,
    /// Momento do primeiro golpe da tentativa avaliada (para contar acertos).
    pub started_at: Option<f64>,
    /// Todas as tentativas terminadas do histórico, da mais antiga para a mais nova.
    pub finished: Vec<Attempt>,
    /// Quando o aperto que quebrou a tentativa anterior já abriu esta: o motivo da quebra.
    pub restarted_after: Option<String>,
}

/// Tempo para o próximo golpe depois de um normal.
pub const NEXT_HIT_MS: f64 = 900.0;
/// Depois de um especial, que tem animação mais longa.
const AFTER_SPECIAL_MS: f64 = 1500.0;
/// Depois de um pulo ou golpe aéreo: o lutador ainda precisa cair.
const AFTER_AIR_MS: f64 = 1600.0;
/// Depois do Drive Impact: o rival bate na parede e desaba.
const AFTER_IMPACT_MS: f64 = 3000.0;
/// Depois de um Super: a cinemática para o jogo.
const AFTER_SUPER_MS: f64 = 9000.0;
/// O golpe atrasado de propósito (`dl.`) ganha esta folga.
const DELAY_MS: f64 = 400.0;
pub const CHARGE_MS: f64 = 600.0;
const MOTION_MS_PER_DIGIT: f64 = 150.0;
const MOTION_MIN_MS: f64 = 250.0;
const SPIN_MS: f64 = 600.0;

fn arrows(digits: &str) -> String {
    digits
        .chars()
        .map(|d| match d {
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
        })
        .collect()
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
struct Point {
    t: f64,
    dir: u8,
}

fn timeline(entries: &[Entry]) -> Vec<Point> {
    let mut out = vec![Point { t: f64::NEG_INFINITY, dir: 5 }];
    for e in entries {
        if e.dir != out[out.len() - 1].dir {
            out.push(Point { t: e.t, dir: e.dir });
        }
    }
    out
}

fn dir_at(line: &[Point], t: f64) -> u8 {
    let mut dir = 5;
    for p in line {
        if p.t > t {
            break;
        }
        dir = p.dir;
    }
    dir
}

/// Direções vistas entre `from` e `to`, incluindo a que estava segurada em `from`.
fn dirs_between(line: &[Point], from: f64, to: f64) -> Vec<u8> {
    let mut out = vec![dir_at(line, from)];
    out.extend(line.iter().filter(|p| p.t > from && p.t <= to).map(|p| p.dir));
    out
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
fn digit_matches(motion: &str, d: u8, digit: char) -> bool {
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

/// Devolve None se o movimento está certo, ou o motivo do erro.
fn check_motion(motion: &str, line: &[Point], t: f64, since: Option<(f64, &str)>) -> Option<String> {
    let floor = since.map_or(f64::NEG_INFINITY, |(at, _)| at);
    if motion.is_empty() {
        return None;
    }
    if motion == "5" {
        return match dir_at(line, t) {
            1..=3 => Some("Esse golpe é em pé: solte o ↓.".to_string()),
            7..=9 => Some("Esse golpe é em pé: solte o ↑.".to_string()),
            _ => None,
        };
    }

    if motion == "360" || motion == "720" {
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
        let full = [2, 4, 6, 8].iter().all(|&c| seen[c] >= need);
        return (!full).then(|| "Giro incompleto: passe por todas as direções.".to_string());
    }

    if let Some((hold, rest)) = charge_parts(motion) {
        let hold_set: Vec<u8> = match single(hold) {
            Some(s) => s.to_vec(),
            None if hold == '4' => vec![1, 4, 7],
            None => vec![digit_value(hold)],
        };
        let hold_s = hold.to_string();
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
        let Some(end) = end else { return Some(format!("Faltou a carga: segure {}.", arrows(&hold_s))) };
        if since.is_some_and(|(at, prev)| prev == motion && end <= at) {
            return Some(format!("Faltou a carga: segure {} de novo depois do golpe anterior.", arrows(&hold_s)));
        }
        if end < t - MOTION_MIN_MS {
            return Some("A carga acabou cedo demais antes do botão.".to_string());
        }
        if end - start < CHARGE_MS {
            return Some(format!(
                "Carga curta: segure {} por mais tempo ({} ms).",
                arrows(&hold_s),
                (end - start).round() as i64
            ));
        }
        let after = dirs_between(line, end, t);
        return (contains_in_order(&after, rest) != rest.chars().count())
            .then(|| format!("Faltou {} depois da carga.", arrows(rest)));
    }

    if motion.chars().count() == 1 {
        let digit = motion.chars().next().unwrap_or('5');
        let now = dir_at(line, t);
        let ok = match single(digit) {
            Some(s) => s.contains(&now),
            None => now == digit_value(digit),
        };
        return (!ok)
            .then(|| format!("Direção errada: esperado {}, veio {}.", arrows(motion), arrows(&now.to_string())));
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
    Some(format!("Faltou {} no movimento {}.", arrows(&missing), arrows(motion)))
}

/// `[d]resto`, ex.: "[4]6" → ('4', "6").
fn charge_parts(motion: &str) -> Option<(char, &str)> {
    let b = motion.as_bytes();
    let ok =
        b.len() >= 4 && b[0] == b'[' && b[1].is_ascii_digit() && b[2] == b']' && b[3..].iter().all(u8::is_ascii_digit);
    ok.then(|| (b[1] as char, &motion[3..]))
}

/// O que cada mecânica não verificada aperta; esses apertos são engolidos sem erro.
fn mechanic_press(label: &str) -> Option<&'static [Button]> {
    match label {
        "DR" | "DRC" | "DP" => Some(&[Button::MP, Button::MK]),
        "DI" => Some(&[Button::HP, Button::HK]),
        _ => None,
    }
}

/// Movimento de verdade (236, [4]6, 360...), e não só uma direção segurada.
fn is_special(step: &Step) -> bool {
    step.motion.chars().count() > 1
}

/// Quanto o passo `i` pode demorar, contando do último aperto lido.
fn time_limit(steps: &[Step], i: usize) -> f64 {
    let mut limit = NEXT_HIT_MS;
    for s in steps[..i].iter().rev() {
        let label = s.label.as_str();
        limit = limit.max(if s.verifiable {
            if is_special(s) { AFTER_SPECIAL_MS } else { NEXT_HIT_MS }
        } else if label.starts_with("SA") || label == "CA" || s.motion.len() >= 6 {
            AFTER_SUPER_MS
        } else if label == "DI" {
            AFTER_IMPACT_MS
        } else if label.contains("j.") || matches!(label, "7" | "8" | "9") {
            AFTER_AIR_MS
        } else {
            NEXT_HIT_MS
        });
        if s.verifiable {
            break;
        }
    }
    if steps[i].label.contains("dl.") { limit + DELAY_MS } else { limit }
}

/// O especial de um botão só feito com dois da mesma família: o jogo solta a versão OD.
fn overdrive_instead(step: &Step, press: &[Button]) -> Option<String> {
    let button = Button::from_id(&step.buttons).filter(|_| is_special(step))?;
    let pool = if PUNCHES.contains(&button) { PUNCHES } else { KICKS };
    let got: Vec<&str> = press.iter().filter(|b| pool.contains(b)).map(|b| b.id()).collect();
    (got.len() > 1).then(|| format!("Saiu a versão OD ({}): aperte só {}.", got.join("+"), step.buttons))
}

/// `since`: o aperto do especial anterior e o movimento dele. O que veio antes já foi gasto nele.
fn evaluate(step: &Step, press: &Entry, line: &[Point], since: Option<(f64, &str)>) -> Option<String> {
    if !buttons_match(&step.buttons, &press.press) {
        let got: Vec<&str> = press.press.iter().map(|b| b.id()).collect();
        return Some(format!("Botão errado: esperado {}, veio {}.", step.buttons, got.join("+")));
    }
    overdrive_instead(step, &press.press).or_else(|| check_motion(&step.motion, line, press.t, since))
}

/// Avalia a tentativa mais recente do combo a partir do histórico de inputs.
/// Com `now`, o último aperto só é julgado quando já não pode mais ganhar um segundo botão
/// ([`SIMULTANEOUS_MS`]): no teclado, os dois botões de um PP nunca chegam juntos.
pub fn judge(steps: &[Step], entries: &[Entry], now: Option<f64>) -> Verdict {
    let Some(first) = steps.iter().position(|s| s.verifiable) else {
        return Verdict {
            steps: steps.iter().map(|_| StepVerdict::of(StepStatus::Skip)).collect(),
            done: true,
            success: false,
            started_at: None,
            finished: vec![],
            restarted_after: None,
        };
    };
    let mut verdict = Verdict {
        steps: steps.iter().map(|_| StepVerdict::of(StepStatus::Pending)).collect(),
        done: false,
        success: false,
        started_at: None,
        finished: vec![],
        restarted_after: None,
    };

    let line = timeline(entries);
    let mut presses: Vec<&Entry> = entries.iter().filter(|e| !e.press.is_empty()).collect();
    let read = presses.len();
    if let Some(now) = now {
        presses.retain(|e| now - e.t > SIMULTANEOUS_MS);
    }
    let unsettled = presses.len() < read;

    let mut finished: Vec<Attempt> = Vec::new();
    let mut restarted_after: Option<String> = None;
    // o último especial que saiu: vale de uma tentativa para a outra, porque o movimento já foi gasto
    let mut since: Option<(f64, &str)> = None;
    let mut k = 0;
    while k < presses.len() {
        // Uma tentativa começa num aperto que acerta o primeiro passo verificável.
        if let Some(start_why) = evaluate(&steps[first], presses[k], &line, since) {
            // Botão certo com movimento errado conta como tentativa falha; outros apertos são ignorados.
            if buttons_match(&steps[first].buttons, &presses[k].press) {
                let failed_start = (0..steps.len())
                    .map(|i| match i.cmp(&first) {
                        std::cmp::Ordering::Less => StepVerdict::of(StepStatus::Skip),
                        std::cmp::Ordering::Equal => StepVerdict::fail(start_why.clone()),
                        std::cmp::Ordering::Greater => StepVerdict::of(StepStatus::Pending),
                    })
                    .collect();
                let started_at = presses[k].t;
                finished.push(Attempt { started_at, success: false, failed_step: Some(first) });
                verdict = Verdict {
                    steps: failed_start,
                    done: true,
                    success: false,
                    started_at: Some(started_at),
                    finished: vec![],
                    restarted_after: None,
                };
            }
            k += 1;
            continue;
        }
        let mut result: Vec<StepVerdict> = (0..steps.len())
            .map(|i| {
                if i < first {
                    StepVerdict::of(StepStatus::Skip)
                } else if i == first {
                    StepVerdict::of(StepStatus::Ok)
                } else {
                    StepVerdict::of(StepStatus::Pending)
                }
            })
            .collect();
        let started_at = presses[k].t;
        let previous_break = restarted_after.take();
        if is_special(&steps[first]) {
            since = Some((started_at, steps[first].motion.as_str()));
        }
        let mut last_ok = started_at;
        let mut last_t = presses[k].t;
        let mut i = first + 1;
        k += 1;
        let mut failed = false;
        // Motivo do último aperto engolido depois de um passo não verificado.
        let mut swallowed_why: Option<String> = None;
        let mut mechanic_seen = false;
        let mut prev_press: Option<(usize, f64)> = Some((i - 1, last_t));
        const DOUBLE_TAP_MS: f64 = 120.0;
        while i < steps.len() {
            let step = &steps[i];
            if !step.verifiable {
                result[i] = StepVerdict::of(StepStatus::Skip);
                i += 1;
                continue;
            }
            let skipped = (!steps[i - 1].verifiable).then(|| &steps[i - 1]);
            if k >= presses.len() {
                break;
            }
            let press = presses[k];
            if press.t - last_t > time_limit(steps, i) {
                let why = swallowed_why.clone().unwrap_or_else(|| {
                    format!("Demorou demais entre os golpes ({} ms).", (press.t - last_t).round() as i64)
                });
                result[i] = StepVerdict::fail(why);
                failed = true;
                break;
            }
            // Double-tap / plink: ignora repetição rápida do mesmo botão do passo anterior se o próximo for diferente
            if let Some((prev_i, prev_t)) = prev_press
                && skipped.is_none()
                && press.t - prev_t <= DOUBLE_TAP_MS
                && !steps[prev_i].buttons.is_empty()
                && steps[prev_i].buttons != step.buttons
                && buttons_match(&steps[prev_i].buttons, &press.press)
                && !buttons_match(&step.buttons, &press.press)
            {
                k += 1;
                continue;
            }
            let mech = skipped.and_then(|s| mechanic_press(&s.label));
            // o aperto da própria mecânica (MP+MK do Drive Rush...) é engolido uma vez
            if let Some(mech) = mech
                && !mechanic_seen
                && has_pair(&press.press, mech)
            {
                mechanic_seen = true;
                last_t = press.t;
                k += 1;
                continue;
            }
            let why = evaluate(step, press, &line, since);
            // mecânica sem aperto conhecido (SA, golpe aéreo...): engole o que não encaixa, guardando o motivo
            if why.is_some() && skipped.is_some() && mech.is_none() {
                swallowed_why = why;
                last_t = press.t;
                k += 1;
                continue;
            }
            if let Some(why) = why {
                // o aperto que quebrou o combo já pode ser o primeiro golpe da próxima tentativa
                if evaluate(&steps[first], press, &line, since).is_none() {
                    restarted_after = Some(why.clone());
                } else {
                    k += 1;
                }
                result[i] = StepVerdict::fail(why);
                failed = true;
                break;
            }
            k += 1;
            last_t = press.t;
            result[i] = StepVerdict { gap: Some(press.t - last_ok), ..StepVerdict::of(StepStatus::Ok) };
            last_ok = press.t;
            if is_special(step) {
                since = Some((press.t, step.motion.as_str()));
            }
            prev_press = Some((i, press.t));
            swallowed_why = None;
            mechanic_seen = false;
            i += 1;
        }
        if !failed
            && !unsettled
            && i < steps.len()
            && let Some(now) = now
            && now - last_t > time_limit(steps, i)
        {
            let why = swallowed_why.unwrap_or_else(|| "Demorou demais: o próximo golpe não veio.".to_string());
            result[i] = StepVerdict::fail(why);
            failed = true;
        }
        let complete = result.iter().all(|s| matches!(s.status, StepStatus::Ok | StepStatus::Skip));
        if failed || complete {
            let failed_step = result.iter().position(|s| s.status == StepStatus::Fail);
            finished.push(Attempt { started_at, success: complete, failed_step });
        }
        verdict = Verdict {
            steps: result,
            done: failed || complete,
            success: complete,
            started_at: Some(started_at),
            finished: vec![],
            restarted_after: previous_break,
        };
    }
    verdict.finished = finished;
    verdict
}
