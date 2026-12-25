use super::route::Need;
use super::timing::{Charge, cancel_limit, charge_of};
use super::types::Button;
use crate::data::{Character, Move};
use crate::notation::{Token, TokenKind, tokenize};
use crate::rhythm::{MoveTime, at_least, move_time};

/// Como o passo se liga ao anterior.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Link {
    /// O primeiro passo, ou passos escritos só com espaço.
    #[default]
    Loose,
    /// `,`: o golpe anterior termina antes.
    Link,
    /// `>`: corta a recuperação do anterior.
    Cancel,
    /// `~`: sequência do próprio golpe.
    Chain,
}

/// Passo que o app só vê em parte. Ele procura o comando certo dentro do tempo e nunca reprova por um aperto
/// diferente: se nada servir, diz que faltou.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Loosely {
    /// Super: qualquer um destes comandos, (movimento, botões).
    Super(Vec<(String, String)>),
    /// Golpe no ar; `airborne` quando o passo anterior já tira o lutador do chão.
    Air {
        airborne: bool,
    },
    DriveRush,
    DriveImpact,
}

pub(crate) fn missing_super(label: &str) -> String {
    let named = label.starts_with("SA") || label == "CA";
    format!("Faltou o {}", if named { label } else { "Super" })
}

impl Loosely {
    /// "Faltou ...", para quando o comando não veio.
    pub fn missing(&self, label: &str) -> String {
        match self {
            Loosely::Super(_) => missing_super(label),
            Loosely::Air { .. } => "Faltou o golpe no ar".to_owned(),
            Loosely::DriveRush => "Faltou o Drive Rush".to_owned(),
            Loosely::DriveImpact => "Faltou o Drive Impact".to_owned(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Step {
    /// Como o passo aparece no combo, ex.: "236HP".
    pub label: String,
    /// Parte direcional: "236", "[4]6", "360", "2" ou "" (sem direção exigida).
    pub motion: String,
    /// Botão exigido: "HP", "P", "PP", "KKK"... ou "" quando não se aplica.
    pub buttons: String,
    /// false para o que o leitor não consegue julgar (direção solta, condição da luta...).
    pub verifiable: bool,
    pub link: Link,
    /// `Some` nos passos procurados com folga (Super, golpe no ar, Drive Rush e Drive Impact).
    pub loosely: Option<Loosely>,
    /// Num cancelamento de normal: até quantos frames depois dele este aperto ainda vale.
    pub late_after: Option<u32>,
    /// Quando o golpe anterior acaba no jogo, em frames desde o aperto dele: antes disso este não sai.
    pub after: Option<u32>,
    /// Os tempos deste golpe no jogo, quando a wiki tem.
    pub game: Option<MoveTime>,
    /// Sem os tempos do jogo: antes disto, em frames, o golpe com certeza não acabou.
    pub at_least: Option<u32>,
    /// Quantos frames depois do golpe anterior a pessoa já viu este pegar no jogo: vale mais que a simulação.
    pub proven: Option<u32>,
    /// Num golpe de carga: (versão comum, versão OD).
    pub charge: Option<(Charge, Charge)>,
    /// Num Super de carga: quantos frames segurar.
    pub super_charge: Option<u32>,
    /// O que o aperto precisa ter no Tekken, no Strive, no Granblue, no 2XKO e no BlazBlue; `None` nos passos do Street Fighter 6.
    pub need: Option<Need>,
}

impl Step {
    /// Por que o leitor não confere este passo; `None` nos que ele confere.
    pub fn unread_reason(&self) -> Option<&'static str> {
        if self.verifiable {
            return None;
        }
        Some(if self.motion.is_empty() {
            "O app não confere esta parte, que é uma mecânica ou condição da luta. Faça no jogo e siga em frente."
        } else {
            "O app não confere direção solta, como um pulo ou uma corrida: só o golpe que vem depois."
        })
    }

    /// Movimento de verdade (236, [4]6, 360...), e não só uma direção segurada.
    pub fn is_special(&self) -> bool {
        self.motion.chars().count() > 1
    }

    /// Golpe comum no chão, de um botão só.
    fn normal(&self) -> Option<Button> {
        Button::from_id(&self.buttons).filter(|_| self.verifiable && self.loosely.is_none() && !self.is_special())
    }

    /// Especial, versão de dois botões ou Drive: o que cancela um normal.
    pub(crate) fn cancels(&self) -> bool {
        match &self.loosely {
            Some(kind) => !matches!(kind, Loosely::Air { .. }),
            None => self.is_special() || (self.buttons.len() > 1 && self.normal().is_none()),
        }
    }
}

fn loose(label: &str, motion: &str) -> Step {
    Step { label: label.into(), motion: motion.into(), ..Step::default() }
}

/// Super por comando: dois quartos de círculo, carga dupla ou dois giros.
pub(crate) fn is_super_motion(motion: &str) -> bool {
    let digits = motion.bytes().filter(u8::is_ascii_digit).count();
    digits >= if motion.starts_with('[') { 4 } else { 6 } || motion == "720"
}

/// Separa "236236P" em ("236236", "P"); o `j.` de um Super no ar não muda o comando.
fn command_of(input: &str) -> Option<(String, String)> {
    let input = input.trim_start_matches("j.");
    let at = input.find(|c: char| c.is_ascii_alphabetic())?;
    Some((input[..at].to_owned(), input[at..].to_owned()))
}

/// Os comandos de um Super escrito pelo nome (`SA3`); `CA` é o de nível 3.
fn super_commands(supers: &[Move], label: &str) -> Vec<(String, String)> {
    let level = if label == "CA" { "SA3" } else { label };
    supers.iter().filter(|m| m.name.contains(level)).filter_map(|m| command_of(&m.input)).collect()
}

/// O comando de um Super escrito pelo nome, como `236236P`.
pub fn super_input(fighter: &Character, label: &str) -> Option<String> {
    super_commands(&fighter.supers, label).into_iter().next().map(|(motion, buttons)| motion + &buttons)
}

/// Quebra um combo em passos, um por golpe ou mecânica, com os tempos comuns.
pub fn parse_combo(input: &str) -> Vec<Step> {
    parse(input, None)
}

/// O mesmo, com os Supers, as cargas e as janelas de cancelamento do lutador.
pub fn parse_combo_for(fighter: &Character, input: &str) -> Vec<Step> {
    parse(input, Some(fighter))
}

/// `[HP]` é um botão segurado, e não três pedaços: os colchetes ficam no nome do golpe. O app vê o aperto, não quanto
/// tempo ele durou.
fn held_buttons(tokens: Vec<Token>) -> Vec<Token> {
    let mut out: Vec<Token> = Vec::with_capacity(tokens.len());
    for t in tokens {
        if t.value == "]"
            && let [.., open, button] = out.as_mut_slice()
            && open.value == "["
            && button.kind == TokenKind::Button
        {
            button.value = format!("[{}]", button.value);
            let button = out.pop();
            out.pop();
            out.extend(button);
            continue;
        }
        out.push(t);
    }
    out
}

fn parse(input: &str, fighter: Option<&Character>) -> Vec<Step> {
    let mut steps: Vec<Step> = Vec::new();
    let mut motion = String::new();
    let mut air = false;
    let mut link = Link::Loose;
    // "dl." (atraso) e "j." (pulo) prefixam o golpe seguinte, não viram passo à parte
    let mut prefix = String::new();
    let mut push = |step: Step, link: &mut Link| steps.push(Step { link: std::mem::take(link), ..step });
    for t in held_buttons(tokenize(input)) {
        match t.kind {
            TokenKind::Dir => {
                if !motion.is_empty() {
                    push(loose(&motion, &motion), &mut link);
                }
                motion = t.value;
            }
            TokenKind::Button => {
                let loosely = if air {
                    Some(Loosely::Air { airborne: false })
                } else {
                    is_super_motion(&motion)
                        .then(|| Loosely::Super(vec![(motion.clone(), t.value.trim_matches(['[', ']']).to_owned())]))
                };
                let step = Step {
                    label: format!("{}{}{}", std::mem::take(&mut prefix), motion, t.value),
                    motion: std::mem::take(&mut motion),
                    buttons: t.value.trim_matches(['[', ']']).to_owned(),
                    verifiable: true,
                    loosely,
                    ..Step::default()
                };
                push(step, &mut link);
                air = false;
            }
            TokenKind::Text if t.value == "j." || t.value == "dl." => {
                // a direção antes do "j." é o pulo (8 j.HK), um passo próprio
                if !motion.is_empty() {
                    let jump = std::mem::take(&mut motion);
                    push(loose(&jump, &jump), &mut link);
                }
                if !prefix.is_empty() {
                    prefix.push(' ');
                }
                prefix.push_str(&t.value);
                air |= t.value == "j.";
            }
            TokenKind::Text => {
                let loosely = match t.value.as_str() {
                    "DR" | "DRC" => Some(Loosely::DriveRush),
                    "DI" => Some(Loosely::DriveImpact),
                    "SA1" | "SA2" | "SA3" | "CA" => {
                        let commands = fighter.map(|f| super_commands(&f.supers, &t.value)).unwrap_or_default();
                        (!commands.is_empty()).then_some(Loosely::Super(commands))
                    }
                    _ => None,
                };
                push(Step { verifiable: loosely.is_some(), loosely, ..loose(&t.value, "") }, &mut link);
            }
            TokenKind::Sep => {
                link = match t.value.as_str() {
                    "," => Link::Link,
                    "~" => Link::Chain,
                    _ => Link::Cancel,
                }
            }
        }
    }
    if !motion.is_empty() {
        push(loose(&motion, &motion), &mut link);
    }
    time_steps(&mut steps, fighter.map(|f| f.id.as_str()));
    steps
}

/// Preenche o que depende do passo anterior e do lutador.
fn time_steps(steps: &mut [Step], fighter: Option<&str>) {
    for i in 0..steps.len() {
        let hold = steps[i].motion.strip_prefix('[').and_then(|m| m.chars().next());
        steps[i].charge = hold.map(|dir| (charge_of(fighter, dir, false), charge_of(fighter, dir, true)));
        if let Some(Loosely::Super(commands)) = &steps[i].loosely {
            let hold = commands.iter().find_map(|(motion, _)| motion.strip_prefix('[')?.chars().next());
            steps[i].super_charge = hold.map(|dir| charge_of(fighter, dir, false).hold);
        }
        let Some((before, [step, ..])) = steps.split_at_mut_checked(i) else { continue };
        let Some(previous) = before.last() else { continue };
        if let Some(Loosely::Air { airborne }) = &mut step.loosely {
            let in_the_air = matches!(previous.loosely, Some(Loosely::Air { .. })) || previous.is_special();
            *airborne = previous.verifiable && (in_the_air || matches!(step.link, Link::Cancel | Link::Chain));
        }
        // o segundo golpe de uma sequência tem janela própria, maior: fica com o tempo comum
        if step.link == Link::Cancel
            && step.cancels()
            && previous.link != Link::Chain
            && let Some(button) = previous.normal()
        {
            step.late_after = Some(cancel_limit(fighter, &previous.motion, button));
        }
    }
    let Some(fighter) = fighter else { return };
    for i in 0..steps.len() {
        if steps[i].verifiable && !matches!(steps[i].loosely, Some(Loosely::Air { .. } | Loosely::DriveRush)) {
            steps[i].game = move_time(fighter, steps, i);
        }
        if steps[i].verifiable {
            steps[i].at_least = at_least(fighter, steps, i);
        }
        if !matches!(steps[i].link, Link::Cancel | Link::Chain) {
            steps[i].after = steps[..i].iter().rev().find(|s| s.verifiable).and_then(|s| s.game).map(|m| m.over);
        }
    }
}
