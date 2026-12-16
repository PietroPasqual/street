//! Notação numérica (numpad) usada pela comunidade de jogos de luta,
//! vista do lado esquerdo da tela: 6 = frente, 4 = trás, 2 = baixo, 5 = neutro.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Dir,
    Button,
    Sep,
    Text,
}

/// Um pedaço do comando. `arrow` só é usado nas direções.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub value: String,
    pub arrow: String,
}

pub fn arrow_for(d: char) -> &'static str {
    match d {
        '1' => "↙",
        '2' => "↓",
        '3' => "↘",
        '4' => "←",
        '6' => "→",
        '7' => "↖",
        '8' => "↑",
        '9' => "↗",
        _ => "",
    }
}

fn dir_to_arrow(dir: &str) -> String {
    dir.chars().map(|c| if c.is_ascii_digit() && c != '0' { arrow_for(c).to_string() } else { c.to_string() }).collect()
}

const SEPS: [&str; 4] = [">", "xx", "~", ","];
const MECHANICS: [&str; 10] = ["SA1", "SA2", "SA3", "CA", "DRC", "DR", "DI", "DP", "OD", "PC"];
const BUTTONS: [&str; 12] = ["LP", "MP", "HP", "LK", "MK", "HK", "PPP", "KKK", "PP", "KK", "P", "K"];

fn first_of<'a>(s: &str, options: &[&'a str]) -> Option<&'a str> {
    options.iter().copied().find(|o| s.starts_with(o))
}

/// Comprimento (em bytes) de `(?:\[[1-9]\])?[1-9]+` no começo de `s`.
fn dir_len(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    let digit = |i: usize| b.get(i).is_some_and(|c| (b'1'..=b'9').contains(c));
    let mut i = 0;
    if b.first() == Some(&b'[') && digit(1) && b.get(2) == Some(&b']') {
        i = 3;
    }
    let start = i;
    while digit(i) {
        i += 1;
    }
    (i > start).then_some(i)
}

/// `[A-Za-zÀ-ú.]` do JavaScript (U+00C0 a U+00FA).
fn is_word(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '.' || ('\u{C0}'..='\u{FA}').contains(&c)
}

fn next_token(rest: &str) -> (Token, usize) {
    let tok = |kind, value: &str| Token { kind, value: value.to_string(), arrow: String::new() };
    if let Some(s) = first_of(rest, &SEPS) {
        return (tok(TokenKind::Sep, s), s.len());
    }
    if let Some(m) = first_of(rest, &MECHANICS).or_else(|| first_of(rest, &["TC", "j."])) {
        return (tok(TokenKind::Text, m), m.len());
    }
    if let Some(spin) = first_of(rest, &["360", "720"]) {
        return (Token { kind: TokenKind::Dir, value: spin.into(), arrow: format!("{spin}°") }, spin.len());
    }
    if let Some(n) = dir_len(rest) {
        let value = &rest[..n];
        return (Token { kind: TokenKind::Dir, value: value.into(), arrow: dir_to_arrow(value) }, n);
    }
    if let Some(b) = first_of(rest, &BUTTONS) {
        return (tok(TokenKind::Button, b), b.len());
    }
    let word: usize = rest.chars().take_while(|c| is_word(*c)).map(char::len_utf8).sum();
    let n = if word > 0 { word } else { rest.chars().next().map_or(0, char::len_utf8) };
    (tok(TokenKind::Text, &rest[..n]), n)
}

pub fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut rest = input.trim();
    while !rest.is_empty() {
        let (token, n) = next_token(rest);
        tokens.push(token);
        rest = rest[n..].trim_start();
    }
    tokens
}

/// Converte a notação numérica em setas legíveis, ex.: "236HP" → "↓↘→ HP".
pub fn to_arrows(input: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut glue = false;
    for t in tokenize(input) {
        let text = if t.kind == TokenKind::Dir { t.arrow.clone() } else { t.value.clone() };
        if text.is_empty() {
            continue;
        }
        match parts.last_mut() {
            Some(last) if glue => last.push_str(&text),
            _ => parts.push(text),
        }
        glue = t.kind == TokenKind::Text && t.value.ends_with('.');
    }
    parts.join(" ")
}
