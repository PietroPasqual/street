//! Os combos do Guilty Gear -Strive- em passos: gatlings, especiais, sequências (`~`) e Roman Cancel.
use super::combo::{Link, Step, is_super_motion};
use super::layout::Layout;
use super::route::{Need, Press, Stance};
use super::types::Button;
use crate::notation::{GGST, TokenKind, tokenize_with};

/// Depois de um golpe comum: gatling, cancelamento ou link.
const AFTER_NORMAL_MS: u32 = 1300;
/// Depois de um especial ou de um golpe segurado.
const AFTER_SPECIAL_MS: u32 = 2200;
/// Depois de um Roman Cancel, que para o jogo e ainda dá para correr.
const AFTER_RC_MS: u32 = 2500;
/// Depois de um Overdrive: a cinemática para o jogo.
const AFTER_SUPER_MS: u32 = 9000;

fn button(value: &str) -> Option<Button> {
    Some(match value {
        "P" => Button::LP,
        "K" => Button::LK,
        "S" => Button::MP,
        "H" => Button::HP,
        "D" => Button::HK,
        _ => return None,
    })
}

#[derive(Default)]
struct Pending {
    label: String,
    motion: String,
    /// `j.`: o golpe sai no ar, onde "em pé" não existe.
    air: bool,
    /// `c.` ou `f.`: golpe em pé, sem o 5 escrito.
    standing: bool,
}

impl Pending {
    fn flush(&mut self, link: &mut Link, steps: &mut Vec<Step>) {
        let p = std::mem::take(self);
        if !p.label.is_empty() {
            steps.push(Step { label: p.label, motion: p.motion, link: std::mem::take(link), ..Step::default() });
        }
    }
}

fn hit(p: Pending, b: Button, hold: bool, link: &mut Link) -> Step {
    let name = Layout::Strive.button(b);
    let written = if hold { format!("[{name}]") } else { name.to_owned() };
    let stance = match p.motion.as_str() {
        _ if p.air => Stance::Any,
        "5" => Stance::Standing,
        "" if p.standing => Stance::Standing,
        _ => Stance::Any,
    };
    let special = p.motion.chars().count() > 1;
    let wait = if is_super_motion(&p.motion) {
        AFTER_SUPER_MS
    } else if special || hold || p.air {
        AFTER_SPECIAL_MS
    } else {
        AFTER_NORMAL_MS
    };
    Step {
        label: format!("{}{written}", p.label),
        // o 5 é a ausência de direção: quem confere é a postura
        motion: if p.motion == "5" { String::new() } else { p.motion },
        buttons: name.to_owned(),
        verifiable: true,
        link: std::mem::take(link),
        need: Some(Need {
            layout: Layout::Strive,
            press: Press::Exactly(vec![b]),
            stance,
            // 6P e 6H são outros golpes; nos outros botões, andar para a frente não muda nada
            neutral: stance == Stance::Standing && matches!(b, Button::LP | Button::HP),
            wait,
            ..Need::default()
        }),
        ..Step::default()
    }
}

pub fn parse(input: &str) -> Vec<Step> {
    let mut steps: Vec<Step> = Vec::new();
    let mut link = Link::Loose;
    let mut p = Pending::default();
    for word in input.split_whitespace() {
        // "[" abre o que se segura: um botão ou uma direção
        let mut hold = false;
        // já saiu um botão desde o último sinal: o seguinte repete a sequência (5HH)
        let mut after_hit = false;
        for t in tokenize_with(word, &GGST) {
            match (t.kind, t.value.as_str()) {
                (TokenKind::Sep, sep) => {
                    p.flush(&mut link, &mut steps);
                    after_hit = false;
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
                    // "665H" é uma corrida e um golpe
                    let dash = dir.strip_prefix("66").filter(|rest| !rest.is_empty());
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
                    if after_hit && p.label.is_empty() {
                        link = Link::Chain;
                    }
                    steps.push(hit(std::mem::take(&mut p), b, hold, &mut link));
                    after_hit = true;
                }
                (TokenKind::Text, "[") => hold = true,
                (TokenKind::Text, "]") => hold = false,
                (TokenKind::Text, prefix @ ("c." | "f." | "j." | "dl.")) => {
                    p.label.push_str(prefix);
                    p.air |= prefix == "j.";
                    p.standing |= matches!(prefix, "c." | "f.");
                }
                (TokenKind::Text, rc @ ("RC" | "YRC" | "PRC" | "RRC" | "BRC")) => {
                    steps.push(Step {
                        label: format!("{}{rc}", std::mem::take(&mut p).label),
                        buttons: "RC".to_owned(),
                        verifiable: true,
                        link: std::mem::take(&mut link),
                        need: Some(Need {
                            layout: Layout::Strive,
                            press: Press::RomanCancel,
                            wait: AFTER_RC_MS,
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
