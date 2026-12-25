//! Os combos do BlazBlue: Central Fiction em passos: golpes, especiais, sequências (`~`), botão segurado, Rapid Cancel,
//! Crush Trigger e Overdrive.
use super::combo::{Link, Step, is_super_motion};
use super::layout::Layout;
use super::route::{Need, Press, Stance};
use super::types::Button;
use crate::data::{Character, Move, Resource};
use crate::notation::{BBCF, TokenKind, tokenize_with};

const AFTER_NORMAL_MS: u32 = 1300;
/// Depois de um especial, de um golpe segurado ou de um golpe no ar.
const AFTER_SPECIAL_MS: u32 = 2200;
/// Depois de um Rapid Cancel ou de um Overdrive, que param o jogo e ainda dão para correr.
const AFTER_CANCEL_MS: u32 = 2500;
/// Depois de um Distortion Drive: a cinemática para o jogo.
const AFTER_SUPER_MS: u32 = 9000;

const ALL: [Button; 4] = [Button::LP, Button::MP, Button::HP, Button::LK];

fn button(value: &str) -> Option<Button> {
    ALL.into_iter().find(|b| Layout::Blazblue.button(*b) == value)
}

/// O movimento e o botão de um comando: `j.236[A]` → (`236`, `A`). O que sai de outro golpe conta pelo fim:
/// `214D~632146D` → (`632146`, `D`).
fn command(input: &str) -> Option<(String, String)> {
    let input = input.rsplit('~').next()?.trim_start_matches("j.");
    let at = input.find(|c: char| c.is_ascii_uppercase())?;
    let motion = input[..at].trim_end_matches('[').to_owned();
    let button = input[at..].chars().take_while(char::is_ascii_uppercase).take(1).collect();
    Some((motion, button))
}

/// Este comando é um Distortion Drive? Cada lutador tem os seus: o 236D da Mai é um, o do Ragna não.
fn is_super(fighter: Option<&Character>, motion: &str, button: &str) -> bool {
    let Some(c) = fighter else { return is_super_motion(motion) };
    let same = |m: &Move| {
        m.input
            .split([' ', '/'])
            .filter_map(command)
            .any(|(own_motion, own_button)| own_motion == motion && own_button == button)
    };
    motion.len() > 1 && c.supers.iter().any(same)
}

/// Golpes que gastam a barra sem ser Distortion Drive: os especiais do Jin com D (25 de Heat) e os do Hakumen (Magatamas).
fn costs_heat(fighter: Option<&Character>, step: &Step, after: Option<&Step>) -> bool {
    let special = step.motion.len() > 1 && !step.buttons.is_empty();
    match fighter.map(|c| c.id.as_str()) {
        Some("jin") => {
            let followup = step.link == Link::Chain && after.is_some_and(|s| s.motion == "22");
            step.buttons == "D" && (special || followup)
        }
        Some("hakumen") => special,
        _ => false,
    }
}

/// O lutador tem um golpe próprio com esta direção e o D (`6D`)?
fn has_drive(fighter: Option<&Character>, dir: char, air: bool) -> bool {
    let Some(c) = fighter else { return false };
    let own = if air { format!("j.{dir}D") } else { format!("{dir}D") };
    let moves = c.specials.iter().chain(&c.supers).chain(&c.key_moves).map(|m| m.input.as_str());
    let written = |input: &str| {
        input
            .match_indices(&own)
            .any(|(i, _)| !input[..i].ends_with(|c: char| c.is_ascii_digit() || c == ']' || (c == '.' && !air)))
    };
    moves.chain(c.combos.iter().map(|x| x.input.as_str())).any(written)
}

/// As direções que valem no aperto. As vizinhas só servem se não forem outro golpe.
fn dirs(fighter: Option<&Character>, dir: char, air: bool, name: &str) -> Vec<u8> {
    match (dir, air) {
        ('5', true) => vec![],
        // no ar a pessoa ainda segura a direção do pulo
        ('2', true) => vec![2, 1, 3],
        ('4', true) => vec![4, 1, 7],
        ('6', true) => vec![6, 3, 9],
        ('8', true) => vec![8, 7, 9],
        // para trás dá o mesmo golpe em pé, menos em quem tem um 4D; para a frente é outro golpe, menos o D de quem não tem 6D
        ('5', _) if name == "D" => {
            let near = [('4', 4), ('6', 6)].into_iter().filter(|(d, _)| !has_drive(fighter, *d, false));
            std::iter::once(5).chain(near.map(|(_, d)| d)).collect()
        }
        ('5', _) => vec![5, 4],
        // o 3C é outro golpe
        ('2', _) if name == "C" => vec![2, 1],
        ('2', _) => vec![2, 1, 3],
        (d, _) => d.to_digit(10).map(|d| d as u8).into_iter().collect(),
    }
}

#[derive(Default)]
struct Pending {
    label: String,
    motion: String,
    /// `j.` ou `tk.`: o golpe sai no ar.
    air: bool,
}

struct Parser<'a> {
    fighter: Option<&'a Character>,
    steps: Vec<Step>,
    link: Link,
    p: Pending,
    /// Veio um `hjc` desde o último golpe.
    high_jump: bool,
}

impl Parser<'_> {
    fn flush(&mut self) {
        let p = std::mem::take(&mut self.p);
        if !p.label.is_empty() {
            let link = std::mem::take(&mut self.link);
            self.steps.push(Step { label: p.label, motion: p.motion, link, ..Step::default() });
        }
    }

    fn push(&mut self, written: &str, buttons: &str, need: Need) {
        let p = std::mem::take(&mut self.p);
        self.steps.push(Step {
            label: format!("{}{written}", p.label),
            buttons: buttons.to_owned(),
            verifiable: true,
            link: std::mem::take(&mut self.link),
            // o 5 é a ausência de direção
            motion: if p.motion == "5" { String::new() } else { p.motion },
            need: Some(Need { layout: Layout::Blazblue, ..need }),
            ..Step::default()
        });
    }

    fn hit(&mut self, b: Button, hold: bool) {
        let name = Layout::Blazblue.button(b);
        let (motion, air) = (self.p.motion.clone(), self.p.air);
        let dir = motion.chars().next().filter(|_| motion.len() == 1);
        let wait = if is_super(self.fighter, &motion, name) {
            AFTER_SUPER_MS
        } else if motion.len() > 1 || hold || air {
            AFTER_SPECIAL_MS
        } else {
            AFTER_NORMAL_MS
        };
        let stance = if std::mem::take(&mut self.high_jump) { Stance::SuperJump } else { Stance::Any };
        let written = if hold { format!("[{name}]") } else { name.to_owned() };
        // dentro de uma sequência sem direção escrita, qualquer uma serve
        let dirs = dir.map(|d| dirs(self.fighter, d, air, name)).unwrap_or_default();
        self.push(&written, name, Need { press: Press::Exactly(vec![b]), stance, dirs, hold, wait, ..Need::default() });
    }

    /// Botões juntos que o app escreve pelo nome. `hold` é o Crush Trigger carregado (`[CT]`).
    fn chord(&mut self, name: &str, hold: bool) {
        self.high_jump = false;
        let together = |n: usize, held| Press::Together { buttons: ALL[..n].to_vec(), held };
        let (buttons, press, wait) = match name {
            "RC" => ("A+B+C", together(3, false), AFTER_CANCEL_MS),
            "OD" => ("A+B+C+D", together(4, true), AFTER_CANCEL_MS),
            "EA" => ("A+B+C+D", together(4, false), AFTER_SUPER_MS),
            "CT" => ("A+B", Press::Exactly(vec![Button::LP, Button::MP]), AFTER_SPECIAL_MS),
            _ => ("B+C", Press::Exactly(vec![Button::MP, Button::HP]), AFTER_SPECIAL_MS),
        };
        let written = if hold { format!("[{name}]") } else { name.to_owned() };
        self.push(&written, buttons, Need { press, hold, wait, ..Need::default() });
    }

    fn word(&mut self, word: &str) {
        let (mut hold, mut release, mut join) = (false, false, false);
        // já saiu um botão desde o último sinal: o seguinte repete a sequência (5CC)
        let mut after_hit = false;
        for t in tokenize_with(word, &BBCF) {
            match (t.kind, t.value.as_str()) {
                (TokenKind::Sep, sep) => {
                    self.flush();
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
                    // "665C" é uma corrida e um golpe
                    let dash = ["66", "44"].into_iter().find(|d| dir.starts_with(d)).unwrap_or_default();
                    if !dash.is_empty() {
                        self.p.label.push_str(dash);
                        self.p.motion = dash.to_owned();
                        self.flush();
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
                        // `B+C`: um aperto só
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
                        self.flush();
                        continue;
                    }
                    self.hit(b, hold);
                    after_hit = true;
                }
                (TokenKind::Text, "[") => (hold, release) = (!release, false),
                (TokenKind::Text, "]") => (release, hold) = (!hold, false),
                (TokenKind::Text, "+") => join = after_hit,
                (TokenKind::Text, prefix @ ("j." | "tk." | "dl.")) => {
                    self.p.label.push_str(prefix);
                    self.p.air |= prefix != "dl.";
                }
                (TokenKind::Text, name @ ("RC" | "OD" | "EA" | "CT" | "Throw")) => {
                    self.chord(name, hold);
                    after_hit = true;
                }
                (TokenKind::Text, other) => {
                    self.high_jump |= other == "hjc";
                    self.p.label.push_str(other);
                    self.flush();
                }
            }
        }
        // `dl. 5C`: o prefixo espera o golpe dele
        if !self.p.label.ends_with('.') {
            self.flush();
        }
    }
}

pub fn parse(fighter: Option<&Character>, input: &str) -> Vec<Step> {
    let mut parser = Parser { fighter, steps: Vec::new(), link: Link::Loose, p: Pending::default(), high_jump: false };
    input.split_whitespace().for_each(|word| parser.word(word));
    parser.flush();
    parser.steps
}

/// O que o combo gasta. O Overdrive é a barra de Burst inteira: ele dá o nome quando o combo usa os dois.
pub fn resource(fighter: Option<&Character>, input: &str) -> Resource {
    let steps = parse(fighter, input);
    let named = |names: &[&str]| steps.iter().any(|s| names.iter().any(|n| s.label.trim_end_matches(']').ends_with(n)));
    if named(&["OD", "EA"]) {
        return Resource::Overdrive;
    }
    let paid = |(i, s): (usize, &Step)| {
        let before = i.checked_sub(1).map(|i| &steps[i]);
        is_super(fighter, &s.motion, &s.buttons) || costs_heat(fighter, s, before)
    };
    if named(&["RC", "CT"]) || steps.iter().enumerate().any(paid) { Resource::Heat } else { Resource::Nenhum }
}
