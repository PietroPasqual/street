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

fn loose(label: &str, motion: &str) -> Step {
    Step { label: label.into(), motion: motion.into(), buttons: String::new(), verifiable: false }
}

/// Quebra um combo em passos, um por golpe ou mecânica.
pub fn parse_combo(input: &str) -> Vec<Step> {
    let mut steps = Vec::new();
    let mut motion = String::new();
    let mut air = false;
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
                    label: format!("{}{}{}", if air { "j." } else { "" }, motion, t.value),
                    motion: std::mem::take(&mut motion),
                    buttons: t.value,
                    verifiable: !air && !super_art,
                });
                air = false;
            }
            TokenKind::Text if t.value == "j." => air = true,
            TokenKind::Text => steps.push(loose(&t.value, "")),
            TokenKind::Sep => {}
        }
    }
    if !motion.is_empty() {
        steps.push(loose(&motion, &motion));
    }
    steps
}
