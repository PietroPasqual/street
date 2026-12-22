use crate::notation::{TokenKind, tokenize};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// Como o passo aparece no combo, ex.: "236HP".
    pub label: String,
    /// Parte direcional: "236", "[4]6", "360", "2" ou "" (sem direção exigida).
    pub motion: String,
    /// Botão exigido: "HP", "P", "PP", "KKK"... ou "" quando não se aplica.
    pub buttons: String,
    /// false para mecânicas que o leitor não consegue julgar (DR, DI, SA, golpes aéreos...).
    pub verifiable: bool,
}

impl Step {
    /// Por que o leitor não confere este passo; `None` nos que ele confere.
    pub fn unread_reason(&self) -> Option<&'static str> {
        if self.verifiable {
            return None;
        }
        Some(match (self.buttons.is_empty(), self.motion.len()) {
            (false, 6..) => {
                "O app não confere Super por comando: o jogo aceita atalhos demais para julgar com segurança."
            }
            (false, _) => "O app não confere golpe no ar: ele não vê quando o lutador sai do chão.",
            (true, 1..) => "O app não confere direção solta, como um pulo: só o golpe que vem depois.",
            (true, 0) => {
                "O app não confere esta parte, que é uma mecânica ou condição da luta. Faça no jogo e siga em frente."
            }
        })
    }
}

fn loose(label: &str, motion: &str) -> Step {
    Step { label: label.into(), motion: motion.into(), buttons: String::new(), verifiable: false }
}

/// Quebra um combo em passos, um por golpe ou mecânica.
pub fn parse_combo(input: &str) -> Vec<Step> {
    let mut steps = Vec::new();
    let mut motion = String::new();
    let mut air = false;
    // "dl." (atraso) e "j." (pulo) prefixam o golpe seguinte, não viram passo à parte
    let mut prefix = String::new();
    for t in tokenize(input) {
        match t.kind {
            TokenKind::Dir => {
                if !motion.is_empty() {
                    steps.push(loose(&motion, &motion));
                }
                motion = t.value;
            }
            TokenKind::Button => {
                // Super Arts por comando (236236, 214214) têm atalhos demais para julgar com segurança
                let super_art = motion.len() >= 6 && motion.bytes().all(|b| b.is_ascii_digit());
                steps.push(Step {
                    label: format!("{}{}{}", std::mem::take(&mut prefix), motion, t.value),
                    motion: std::mem::take(&mut motion),
                    buttons: t.value,
                    verifiable: !air && !super_art,
                });
                air = false;
            }
            TokenKind::Text if t.value == "j." || t.value == "dl." => {
                // a direção antes do "j." é o pulo (8 j.HK), um passo próprio
                if !motion.is_empty() {
                    let pulo = std::mem::take(&mut motion);
                    steps.push(loose(&pulo, &pulo));
                }
                if !prefix.is_empty() {
                    prefix.push(' ');
                }
                prefix.push_str(&t.value);
                air |= t.value == "j.";
            }
            TokenKind::Text => steps.push(loose(&t.value, "")),
            TokenKind::Sep => {}
        }
    }
    if !motion.is_empty() {
        steps.push(loose(&motion, &motion));
    }
    steps
}
