//! Os combos do 2XKO em passos: golpes de uma direção e um botão, continuações (`~`), botão segurado, Supers e Ultimate.
use super::combo::{Link, Step};
use super::layout::Layout;
use super::route::{Need, Press, Stance};
use super::types::Button;
use crate::data::{Character, Resource};
use crate::notation::{TokenKind, XKO, tokenize_with};

const AFTER_NORMAL_MS: u32 = 1300;
/// Depois de um especial, de um golpe segurado ou de um golpe no ar.
const AFTER_SPECIAL_MS: u32 = 2200;
/// Depois de um Super: a cinemática para o jogo.
const AFTER_SUPER_MS: u32 = 6000;
const AFTER_ULTIMATE_MS: u32 = 9000;

const ATTACKS: [Button; 3] = [Button::LP, Button::MP, Button::HP];

fn button(value: &str) -> Option<Button> {
    Some(match value {
        "L" => Button::LP,
        "M" => Button::MP,
        "H" => Button::HP,
        "S1" => Button::LK,
        "S2" => Button::MK,
        "T" => Button::HK,
        _ => return None,
    })
}

/// O campeão tem um golpe próprio com esta direção e este botão no chão (`6S1`)?
fn has_move(fighter: Option<&Character>, dir: char, name: &str) -> bool {
    let Some(c) = fighter else { return false };
    let moves = c.specials.iter().chain(&c.supers).chain(&c.key_moves).map(|m| m.input.as_str());
    let written = |input: &str| {
        input.match_indices(dir).any(|(i, _)| {
            let own = !input[..i].ends_with(['.', dir]);
            own && input[i + 1..].trim_start_matches(['[', '{']).starts_with(name)
        })
    };
    moves.chain(c.combos.iter().map(|x| x.input.as_str())).any(written)
}

/// As direções que valem no aperto. As vizinhas só servem se não forem outro golpe do campeão.
fn dirs(fighter: Option<&Character>, dir: char, air: bool, name: &str) -> Vec<u8> {
    let near = |own: u8, others: &[char]| {
        let free = others.iter().filter(|d| !has_move(fighter, **d, name)).filter_map(|d| d.to_digit(10));
        std::iter::once(own).chain(free.map(|d| d as u8)).collect()
    };
    match (dir, air) {
        // no ar a pessoa ainda segura a direção do pulo
        ('2', true) => vec![2, 1, 3],
        ('4', true) => vec![4, 1, 7],
        ('6', true) => vec![6, 3, 9],
        ('5', true) => vec![],
        ('5', _) => near(5, &['4', '6']),
        ('2', _) => near(2, &['1', '3']),
        (d, _) => d.to_digit(10).map(|d| d as u8).into_iter().collect(),
    }
}

#[derive(Default)]
struct Pending {
    label: String,
    motion: String,
    /// `j.`: o golpe sai no ar.
    air: bool,
}

impl Pending {
    fn flush(&mut self, link: &mut Link, steps: &mut Vec<Step>) {
        let p = std::mem::take(self);
        if !p.label.is_empty() {
            steps.push(Step { label: p.label, motion: p.motion, link: std::mem::take(link), ..Step::default() });
        }
    }
}

struct Parser<'a> {
    fighter: Option<&'a Character>,
    steps: Vec<Step>,
    link: Link,
    p: Pending,
    /// Veio um super pulo desde o último golpe.
    super_jump: bool,
}

impl Parser<'_> {
    fn hit(&mut self, written: &str, buttons: &str, press: Press, hold: bool, wait: u32) {
        let p = std::mem::take(&mut self.p);
        let link = std::mem::take(&mut self.link);
        // dentro de uma sequência sem direção escrita, qualquer uma serve
        let dir = p.motion.chars().next().filter(|_| p.motion.len() == 1);
        self.steps.push(Step {
            label: format!("{}{written}", p.label),
            buttons: buttons.to_owned(),
            verifiable: true,
            link,
            need: Some(Need {
                layout: Layout::Xko,
                press,
                stance: if std::mem::take(&mut self.super_jump) { Stance::SuperJump } else { Stance::Any },
                dirs: dir.map(|d| dirs(self.fighter, d, p.air, buttons)).unwrap_or_default(),
                hold,
                wait,
                ..Need::default()
            }),
            // o 5 é a ausência de direção
            motion: if p.motion == "5" { String::new() } else { p.motion },
            ..Step::default()
        });
    }

    fn word(&mut self, word: &str) {
        let (mut hold, mut partial, mut release, mut join) = (false, false, false, false);
        // já saiu um botão desde o último sinal: o seguinte repete a sequência (5LL)
        let mut after_hit = false;
        for t in tokenize_with(word, &XKO) {
            match (t.kind, t.value.as_str()) {
                (TokenKind::Sep, sep) => {
                    self.p.flush(&mut self.link, &mut self.steps);
                    after_hit = false;
                    self.link = match sep {
                        "," => Link::Link,
                        "~" => Link::Chain,
                        _ => Link::Cancel,
                    };
                }
                (TokenKind::Dir, dir) => {
                    if after_hit {
                        self.link = Link::Chain;
                    }
                    // "66M" é uma corrida e um golpe
                    let dash = ["66", "44"].into_iter().find(|d| dir.starts_with(d)).unwrap_or_default();
                    if !dash.is_empty() {
                        self.p.label.push_str(dash);
                        self.p.motion = dash.to_owned();
                        self.p.flush(&mut self.link, &mut self.steps);
                    }
                    let own = &dir[dash.len()..];
                    self.p.label.push_str(own);
                    self.p.motion.push_str(own);
                }
                (TokenKind::Button, value) => {
                    let Some(b) = button(value) else { continue };
                    if std::mem::take(&mut join)
                        && let Some(Step {
                            label, buttons, need: Some(Need { press: Press::Exactly(held), .. }), ..
                        }) = self.steps.last_mut()
                    {
                        // `M+H`: um aperto só
                        held.push(b);
                        label.push_str(&format!("+{value}"));
                        buttons.push_str(&format!("+{value}"));
                        continue;
                    }
                    if after_hit && self.p.label.is_empty() {
                        self.link = Link::Chain;
                    }
                    if release {
                        self.p.label.push_str(&format!("]{value}["));
                        self.p.flush(&mut self.link, &mut self.steps);
                        continue;
                    }
                    let written = match (hold, partial) {
                        (true, _) => format!("[{value}]"),
                        (_, true) => format!("{{{value}}}"),
                        _ => value.to_owned(),
                    };
                    let normal = ATTACKS.contains(&b) && !hold && !partial && !self.p.air;
                    let wait = if normal { AFTER_NORMAL_MS } else { AFTER_SPECIAL_MS };
                    self.hit(&written, value, Press::Exactly(vec![b]), hold, wait);
                    after_hit = true;
                }
                (TokenKind::Text, "[") => (hold, release) = (!release, false),
                (TokenKind::Text, "]") => (release, hold) = (!hold, false),
                (TokenKind::Text, "{") => partial = true,
                (TokenKind::Text, "}") => partial = false,
                (TokenKind::Text, "+") => join = after_hit,
                (TokenKind::Text, prefix @ ("j." | "dl." | "!")) => {
                    self.p.label.push_str(prefix);
                    self.p.air |= prefix == "j.";
                }
                (TokenKind::Text, own @ ("Super1" | "Super2")) => {
                    let main = if own == "Super1" { Button::LK } else { Button::MK };
                    let names = format!("{} com L, M ou H", Layout::Xko.button(main));
                    let press = Press::With { main, any: ATTACKS.to_vec() };
                    self.hit(
                        &if hold { format!("[{own}]") } else { own.to_owned() },
                        &names,
                        press,
                        hold,
                        AFTER_SUPER_MS,
                    );
                    after_hit = true;
                }
                (TokenKind::Text, "Ultimate") => {
                    let press = Press::Exactly(vec![Button::LK, Button::MK]);
                    self.hit("Ultimate", "S1+S2", press, false, AFTER_ULTIMATE_MS);
                    after_hit = true;
                }
                (TokenKind::Text, "Throw") => {
                    let press = Press::Exactly(vec![Button::MP, Button::HP]);
                    self.hit("Throw", "M+H", press, false, AFTER_SPECIAL_MS);
                    after_hit = true;
                }
                (TokenKind::Text, other) => {
                    self.super_jump |= other == "sj";
                    self.p.label.push_str(other);
                    self.p.flush(&mut self.link, &mut self.steps);
                }
            }
        }
        // `dl. 5H`: o prefixo espera o golpe dele
        if !self.p.label.ends_with('.') {
            self.p.flush(&mut self.link, &mut self.steps);
        }
    }
}

pub fn parse(fighter: Option<&Character>, input: &str) -> Vec<Step> {
    let mut parser = Parser { fighter, steps: Vec::new(), link: Link::Loose, p: Pending::default(), super_jump: false };
    input.split_whitespace().for_each(|word| parser.word(word));
    parser.p.flush(&mut parser.link, &mut parser.steps);
    parser.steps
}

/// Quantas barras o combo gasta: uma em cada Super, três no Ultimate, que é o teto da barra.
pub fn resource(input: &str) -> Resource {
    let bars: u32 = input
        .split_whitespace()
        .flat_map(|word| tokenize_with(word, &XKO))
        .map(|t| match t.value.as_str() {
            "Super1" | "Super2" => 1,
            "Ultimate" => 3,
            _ => 0,
        })
        .sum();
    match bars {
        0 => Resource::Nenhum,
        1 => Resource::Bar1,
        2 => Resource::Bar2,
        _ => Resource::Bar3,
    }
}
