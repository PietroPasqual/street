//! Os combos do Granblue Fantasy Versus: Rising em passos: Triple Attack, especiais, sequências (`~`) e Raging Strike.
use super::combo::{Link, Step};
use super::layout::Layout;
use super::route::{Need, Press, Simple, Stance};
use super::types::Button;
use crate::data::Resource;
use crate::notation::{GBVSR, TokenKind, tokenize_with};

/// Depois de um golpe comum: Triple Attack, cancelamento ou link.
const AFTER_NORMAL_MS: u32 = 1300;
/// Depois de um especial ou de um golpe segurado.
const AFTER_SPECIAL_MS: u32 = 2200;
/// Depois do Raging Strike, que deixa correr até o rival.
const AFTER_RAGING_MS: u32 = 2500;
/// Depois de uma Skybound Art: a cinemática para o jogo.
const AFTER_SUPER_MS: u32 = 9000;

const ANY_DIR: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9];
const ATTACKS: [Button; 3] = [Button::LP, Button::MP, Button::HP];

fn button(value: &str) -> Option<Button> {
    Some(match value {
        "L" => Button::LP,
        "M" => Button::MP,
        "H" => Button::HP,
        "U" => Button::LK,
        "S" => Button::MK,
        _ => return None,
    })
}

/// O comando das Skybound Arts. O 632146 também é longo, mas é um especial (quase sempre um agarrão).
fn is_art(motion: &str) -> bool {
    matches!(motion, "236236" | "214214" | "720")
}

/// Com qual direção o botão Skill faz o golpe deste comando, pela lista de cada lutador na Dustloop.
fn simple_dirs(fighter: &str, motion: &str) -> Option<&'static [u8]> {
    Some(match (fighter, motion) {
        ("gran" | "djeeta" | "katalina", "214") => &[2, 4],
        ("narmaya" | "narmaya-ex", "236") => &[2, 5],
        ("soriz", "214") => &[2],
        ("soriz" | "ladiva", "236") => &[6],
        ("ladiva" | "eustace", "623") => &[2],
        ("zeta" | "id", "623") => &[2, 6],
        ("yuel", "623") => &[5, 6],
        ("vaseraga", "214") => &[5],
        ("id", "214") => &[4, 5],
        ("anre" | "seox", "[2]8") => &[2],
        ("belial", "632146") => &[2],
        ("ilsa", "632146") => &[6],
        (_, "236" | "360" | "720" | "[2]8" | "236236") => &[5],
        (_, "623" | "[4]6") => &[6],
        (_, "214" | "632146" | "214214") => &[4],
        (_, "22") => &[2],
        _ => return None,
    })
}

/// O comando simples: Skill no lugar do movimento. A Skybound Art também pede o agarrão.
fn simple(fighter: &str, motion: &str, b: Button, air: bool) -> Option<Simple> {
    let dirs = simple_dirs(fighter, motion)?;
    let mut buttons = vec![Button::MK];
    if b != Button::LP && !(is_art(motion) && b == Button::HP) {
        buttons.push(b);
    }
    if is_art(motion) {
        buttons.push(Button::HK);
    }
    Some(Simple { dirs: if air { ANY_DIR } else { dirs }, buttons })
}

#[derive(Default)]
struct Pending {
    label: String,
    motion: String,
    /// `j.`: o golpe sai no ar, onde "em pé" não existe.
    air: bool,
    /// `c.`: abre o Triple Attack.
    close: bool,
    /// `f.`: golpe em pé, sem o 5 escrito.
    far: bool,
}

impl Pending {
    fn flush(&mut self, link: &mut Link, steps: &mut Vec<Step>) {
        let p = std::mem::take(self);
        if !p.label.is_empty() {
            steps.push(Step { label: p.label, motion: p.motion, link: std::mem::take(link), ..Step::default() });
        }
    }
}

fn hit(fighter: &str, p: Pending, b: Button, hold: bool, triple: bool, link: &mut Link) -> Step {
    let name = Layout::Granblue.button(b);
    let written = if hold { format!("[{name}]") } else { name.to_owned() };
    let standing = !p.air && (p.motion == "5" || (p.motion.is_empty() && (p.close || p.far || triple)));
    let special = p.motion.chars().count() > 1;
    let wait = if is_art(&p.motion) {
        AFTER_SUPER_MS
    } else if special || hold || p.air {
        AFTER_SPECIAL_MS
    } else {
        AFTER_NORMAL_MS
    };
    Step {
        label: format!("{}{written}", p.label),
        buttons: name.to_owned(),
        verifiable: true,
        link: std::mem::take(link),
        need: Some(Need {
            layout: Layout::Granblue,
            // no segundo e no terceiro golpe do Triple Attack, L, M e H fazem o mesmo
            press: if triple { Press::AnyOf(ATTACKS.to_vec()) } else { Press::Exactly(vec![b]) },
            stance: if standing { Stance::Standing } else { Stance::Any },
            // 6U costuma ser outro golpe
            neutral: standing && b == Button::LK,
            simple: simple(fighter, &p.motion, b, p.air),
            wait,
            ..Need::default()
        }),
        // o 5 é a ausência de direção: quem confere é a postura
        motion: if p.motion == "5" { String::new() } else { p.motion },
        ..Step::default()
    }
}

pub fn parse(fighter: Option<&str>, input: &str) -> Vec<Step> {
    let fighter = fighter.unwrap_or_default();
    let mut steps: Vec<Step> = Vec::new();
    let mut link = Link::Loose;
    let mut p = Pending::default();
    for word in input.split_whitespace() {
        // "[" abre o que se segura: um botão ou uma direção
        let mut hold = false;
        // já saiu um botão desde o último sinal: o seguinte repete a sequência (5UU)
        let mut after_hit = false;
        // quantos golpes do Triple Attack ainda cabem (c.HHH)
        let mut triple = 0;
        for t in tokenize_with(word, &GBVSR) {
            match (t.kind, t.value.as_str()) {
                (TokenKind::Sep, sep) => {
                    p.flush(&mut link, &mut steps);
                    after_hit = false;
                    triple = 0;
                    link = match sep {
                        "," => Link::Link,
                        "~" => Link::Chain,
                        _ => Link::Cancel,
                    };
                }
                (TokenKind::Dir, dir) => {
                    if after_hit {
                        link = Link::Chain;
                    }
                    // "66H" é uma corrida e um golpe
                    let dash = dir.strip_prefix("66");
                    let own = dash.unwrap_or(dir);
                    if dash.is_some() {
                        p.label.push_str("66");
                        p.motion = "66".to_owned();
                        p.flush(&mut link, &mut steps);
                    }
                    p.label.push_str(own);
                    p.motion.push_str(own);
                }
                (TokenKind::Button, value) => {
                    let Some(b) = button(value) else { continue };
                    let bare = p.label.is_empty();
                    if after_hit && bare {
                        link = Link::Chain;
                    }
                    let follows = after_hit && bare && triple > 0 && ATTACKS.contains(&b);
                    // sem golpe de perto, a sequência sai do 5: 2B `5HHH`, Narmaya `5LLL`
                    let opens = p.close || p.motion == "5";
                    triple = match (opens, follows) {
                        (true, _) => 2,
                        (_, true) => triple - 1,
                        _ => 0,
                    };
                    steps.push(hit(fighter, std::mem::take(&mut p), b, hold, follows, &mut link));
                    after_hit = true;
                }
                (TokenKind::Text, "[") => hold = true,
                (TokenKind::Text, "]") => hold = false,
                (TokenKind::Text, prefix @ ("c." | "f." | "j." | "dl.")) => {
                    p.label.push_str(prefix);
                    p.air |= prefix == "j.";
                    p.close |= prefix == "c.";
                    p.far |= prefix == "f.";
                }
                (TokenKind::Text, raging @ ("RS" | "RC")) => {
                    steps.push(Step {
                        label: format!("{}{raging}", std::mem::take(&mut p).label),
                        buttons: "M+H".to_owned(),
                        verifiable: true,
                        link: std::mem::take(&mut link),
                        need: Some(Need {
                            layout: Layout::Granblue,
                            press: Press::Exactly(vec![Button::MP, Button::HP]),
                            wait: AFTER_RAGING_MS,
                            ..Need::default()
                        }),
                        ..Step::default()
                    });
                    after_hit = true;
                }
                (TokenKind::Text, other) => {
                    p.label.push_str(other);
                    p.flush(&mut link, &mut steps);
                }
            }
        }
        // `dl. 5H`: o prefixo espera o golpe dele
        if !p.label.ends_with('.') {
            p.flush(&mut link, &mut steps);
        }
    }
    p.flush(&mut link, &mut steps);
    steps
}

/// O que o combo gasta: a Bravura é a mais rara das duas, então ela dá o nome quando o combo usa as duas.
pub fn resource(input: &str) -> Resource {
    let steps = parse(None, input);
    let has = |f: &dyn Fn(&Step) -> bool| steps.iter().any(f);
    if has(&|s| s.label.ends_with("RS")) {
        Resource::Bravery
    } else if has(&|s| is_art(&s.motion) || (s.need.is_some() && s.is_special() && s.buttons == "U")) {
        Resource::Skybound
    } else {
        Resource::Nenhum
    }
}
