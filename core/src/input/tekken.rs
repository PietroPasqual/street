//! Os combos do Tekken 8 em passos: um por aperto. `>` separa golpes, `,` e `~` seguem a sequência e `:` é just frame.
use super::combo::{Link, Step};
use super::layout::Layout;
use super::route::{Exact, Need, Press, Stance};
use super::types::Button;
use crate::notation::{TEKKEN, TokenKind, tokenize_with};

/// Até o próximo golpe do combo: cabe o rival girando no Tornado e uma corrida.
const NEXT_MOVE_MS: u32 = 2500;
/// Até o próximo botão da mesma sequência, com folga para os golpes que atrasam.
const SAME_STRING_MS: u32 = 1500;

/// Crouch dash: f, n, d, df.
const CROUCH_DASH: &str = "6523";

/// Janelas dos just frames medidas em frames desde o aperto anterior, da Wavu Wiki (dezembro de 2026).
/// Dentro de sequências (`3,4:4`) a wiki conta do segundo golpe, que o app não vê começar: ficam sem número.
const WINDOWS: [(&str, (u32, u32)); 3] = [("df+3:4", (1, 2)), ("OTG.d+4:1", (15, 18)), ("FC.df+1:4", (16, 19))];

/// A direção em número; maiúscula é segurada, e o app lê as duas do mesmo jeito.
fn digit(dir: &str) -> char {
    match dir.replace('/', "").to_ascii_lowercase().as_str() {
        "f" => '6',
        "b" => '4',
        "u" => '8',
        "d" => '2',
        "df" => '3',
        "db" => '1',
        "uf" => '9',
        "ub" => '7',
        _ => '5',
    }
}

fn limbs(value: &str) -> Vec<Button> {
    let one = |c| match c {
        '1' => Some(Button::LP),
        '2' => Some(Button::MP),
        '3' => Some(Button::LK),
        '4' => Some(Button::MK),
        _ => None,
    };
    value.chars().filter_map(one).collect()
}

/// O que se junta até o botão chegar.
#[derive(Default)]
struct Pending {
    label: String,
    path: String,
    stance: Stance,
    rage: bool,
    /// O último sinal foi `:`.
    exact: bool,
    /// Nada entre a direção e o botão: ela fica segurada no aperto.
    joined: bool,
}

impl Pending {
    /// Direção que terminou sem botão: uma postura ou um pulo.
    fn flush(&mut self, link: &mut Link, steps: &mut Vec<Step>) {
        let done = std::mem::take(self);
        let label = done.label.trim_end_matches([',', '~', ':']).to_owned();
        if !label.is_empty() {
            steps.push(Step { label, motion: done.path, link: std::mem::take(link), ..Step::default() });
        }
    }

    fn hit(&mut self, value: &str, link: &mut Link, steps: &mut Vec<Step>) {
        let p = std::mem::take(self);
        let opens_move = p.label.is_empty() && *link != Link::Chain;
        let stance = if p.path.is_empty() && opens_move { Stance::Standing } else { p.stance };
        let exact = p.exact.then(|| match (p.path.as_str(), link_label(steps, value)) {
            ("", whole) => Exact::After(WINDOWS.iter().find(|(name, _)| Some(*name) == whole.as_deref()).map(|w| w.1)),
            // Shaheen: da frente até o trás com o botão; King: do segundo toque até o agarrão
            ("64" | "666", _) => Exact::Motion { from_end: 2, max: Some(6) },
            _ => Exact::Motion { from_end: 1, max: None },
        });
        // `f:3` e `CD.2` já trazem o próprio sinal
        let plus = if p.joined && !p.label.ends_with([':', ',', '~', '.']) && !p.path.is_empty() { "+" } else { "" };
        steps.push(Step {
            label: format!("{}{plus}{value}", p.label),
            buttons: value.to_owned(),
            verifiable: true,
            link: std::mem::take(link),
            need: Some(Need {
                layout: Layout::Tekken,
                press: Press::Exactly(limbs(value)),
                stance,
                held: p.joined && !p.path.is_empty(),
                rage: p.rage,
                exact,
                wait: NEXT_MOVE_MS,
                ..Need::default()
            }),
            motion: p.path,
            ..Step::default()
        });
    }
}

/// "df+3:4": o aperto anterior com este, como a tabela de janelas escreve. Só quando o anterior abre o golpe.
fn link_label(steps: &[Step], value: &str) -> Option<String> {
    let before = steps.last().filter(|s| s.link != Link::Chain)?;
    Some(format!("{}:{value}", before.label))
}

pub fn parse(input: &str) -> Vec<Step> {
    let mut steps: Vec<Step> = Vec::new();
    let mut link = Link::Loose;
    let mut p = Pending::default();
    for word in input.split_whitespace() {
        for t in tokenize_with(word, &TEKKEN) {
            match t.kind {
                TokenKind::Sep if matches!(t.value.as_str(), ">" | "xx") => {
                    p.flush(&mut link, &mut steps);
                    link = Link::Link;
                }
                TokenKind::Sep => {
                    p.joined = false;
                    p.exact = t.value == ":";
                    if p.label.is_empty() {
                        link = Link::Chain;
                    } else {
                        p.label.push_str(&t.value);
                    }
                }
                TokenKind::Dir => {
                    p.label.push_str(&t.value);
                    let next = digit(&t.value);
                    // `CD.df+1`: o crouch dash já termina em df
                    if !(p.path == CROUCH_DASH && next == '3') {
                        p.path.push(next);
                    }
                    p.joined = true;
                }
                TokenKind::Button => {
                    // `f:3`: a direção continua segurada
                    p.joined |= p.exact && !p.path.is_empty();
                    p.hit(&t.value, &mut link, &mut steps);
                }
                TokenKind::Text => {
                    // `f,hcf+1` é um movimento só; `F~DEW.` é uma direção e uma postura
                    if !p.path.is_empty() && motion_of(&t.value).is_none() {
                        p.flush(&mut link, &mut steps);
                        link = Link::Chain;
                    }
                    text(&t.value, &mut p, &mut link, &mut steps);
                }
            }
        }
        // `FC. df+1`: o prefixo espera o golpe dele
        if !p.label.ends_with('.') {
            p.flush(&mut link, &mut steps);
        }
    }
    p.flush(&mut link, &mut steps);
    steps
}

/// Os movimentos escritos por nome.
fn motion_of(word: &str) -> Option<&'static str> {
    Some(match word {
        "qcf" => "236",
        "qcb" => "214",
        "hcf" => "41236",
        "hcb" => "63214",
        "CD." => CROUCH_DASH,
        _ => return None,
    })
}

/// Palavras: posturas e estados que vêm antes do golpe, golpes com nome próprio e marcadores do combo.
fn text(value: &str, p: &mut Pending, link: &mut Link, steps: &mut Vec<Step>) {
    if let Some(motion) = motion_of(value) {
        p.label.push_str(value);
        if value == "CD." {
            // `DF~CD.2`: o que veio antes é o fim do golpe anterior
            p.path.clear();
        }
        p.path.push_str(motion);
        p.stance = Stance::Any;
        // depois do crouch dash o botão sai com df segurado; na meia-lua, com a última direção
        p.joined = value != "CD.";
        return;
    }
    match value {
        // os Wind God Fists: o elétrico pede o 2 no mesmo frame do df
        "EWGF" | "PEWGF" | "DEWGF" | "EWHF" | "WGF" => {
            steps.push(Step {
                label: value.to_owned(),
                motion: CROUCH_DASH.to_owned(),
                buttons: "2".to_owned(),
                verifiable: true,
                link: std::mem::take(link),
                need: Some(Need {
                    layout: Layout::Tekken,
                    press: Press::Exactly(vec![Button::MP]),
                    held: true,
                    exact: (value != "WGF").then_some(Exact::Motion { from_end: 1, max: Some(0) }),
                    wait: NEXT_MOVE_MS,
                    ..Need::default()
                }),
                ..Step::default()
            });
        }
        "HB!" => {
            p.hit("2+3", link, steps);
            if let Some(step) = steps.last_mut() {
                step.label = value.to_owned();
                step.need.iter_mut().for_each(|n| n.stance = Stance::Any);
            }
        }
        "ws" | "WS" => (p.label, p.stance) = (value.to_owned(), Stance::Rising),
        "iws" | "iWS" => (p.label, p.stance) = (value.to_owned(), Stance::Instant),
        "wr" | "WR" => (p.label, p.stance) = (value.to_owned(), Stance::Running),
        "ss" | "SS." => (p.label, p.stance) = (value.to_owned(), Stance::Sidestep),
        prefix if prefix.ends_with('.') => {
            p.label.push_str(prefix);
            p.rage |= prefix == "R.";
        }
        _ => {
            p.label.push_str(value);
            p.flush(link, steps);
        }
    }
}

/// O tempo que o próximo passo tem, contando do último aperto.
pub fn limit(link: Link) -> u32 {
    if link == Link::Chain { SAME_STRING_MS } else { NEXT_MOVE_MS }
}
