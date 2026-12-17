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

/// Como o jogo escreve direções e botões.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// Direções em números do teclado numérico (`236`), botões em letras (`HP`, `S`).
    Numpad,
    /// Tekken: direções em letras (`f`, `d/f`, `F` segurado) e os quatro membros em números (`1` a `4`).
    Tekken,
}

/// Botões e mecânicas de um jogo. As mecânicas (e prefixos como `j.`) aparecem como texto; a ordem importa:
/// o primeiro que casar ganha, então os mais longos vêm antes.
#[derive(Debug, PartialEq, Eq)]
pub struct Notation {
    pub style: Style,
    pub buttons: &'static [&'static str],
    pub mechanics: &'static [&'static str],
}

pub const SF6: Notation = Notation {
    style: Style::Numpad,
    buttons: &["LP", "MP", "HP", "LK", "MK", "HK", "PPP", "KKK", "PP", "KK", "P", "K"],
    mechanics: &["SA1", "SA2", "SA3", "CA", "DRC", "DR", "DI", "DP", "OD", "PC", "TC", "j."],
};

/// Guilty Gear -Strive-: P, K, S, H (Heavy Slash) e D (Dust), mais os Roman Cancels e os prefixos de posição.
pub const GGST: Notation = Notation {
    style: Style::Numpad,
    buttons: &["P", "K", "S", "H", "D"],
    mechanics: &["YRC", "PRC", "RRC", "BRC", "RC", "FD", "WA", "DS", "IAD", "hjc", "jc", "j.", "c.", "f.", "dl.", "dc"],
};

/// Tekken 8: 1 e 2 são os socos (esquerdo e direito), 3 e 4 os chutes; `+` junta botões apertados juntos.
/// Mecânicas: levantando (ws), correndo (wr), passo lateral (ss, SSL, SSR), agachado (FC), Counter Hit (CH)
/// e os marcadores de combo (T! Tornado, W! parede, H! Heat, FB! chão quebrado, B! Balcony).
pub const TEKKEN: Notation = Notation {
    style: Style::Tekken,
    buttons: &[
        "1+2+3+4", "1+2+3", "1+2+4", "1+3+4", "2+3+4", "1+2", "1+3", "1+4", "2+3", "2+4", "3+4", "1", "2", "3", "4",
    ],
    mechanics: &[
        "HB!", "FB!", "WB!", "FH!", "WH!", "T!", "W!", "H!", "B!", "CH", "FC", "iWS", "WS", "ws", "WR", "wr", "SSL",
        "SSR", "SS", "ssl", "ssr", "ss", "qcf", "qcb", "hcf", "hcb", "BT", "OTG",
    ],
};

/// Direções do Tekken, das mais longas para as mais curtas. Maiúscula é segurada (`F` = segure para frente).
const TEKKEN_DIRS: [(&str, &str); 26] = [
    ("d/f", "↘"),
    ("d/b", "↙"),
    ("u/f", "↗"),
    ("u/b", "↖"),
    ("D/F", "↘"),
    ("D/B", "↙"),
    ("U/F", "↗"),
    ("U/B", "↖"),
    ("df", "↘"),
    ("db", "↙"),
    ("uf", "↗"),
    ("ub", "↖"),
    ("DF", "↘"),
    ("DB", "↙"),
    ("UF", "↗"),
    ("UB", "↖"),
    ("f", "→"),
    ("b", "←"),
    ("d", "↓"),
    ("u", "↑"),
    ("n", "N"),
    ("F", "→"),
    ("B", "←"),
    ("D", "↓"),
    ("U", "↑"),
    ("N", "N"),
];

/// Uma direção do Tekken no começo de `s`, se ela não for o começo de uma palavra (`d` de `dash` não é baixo).
fn tekken_dir(s: &str) -> Option<(&'static str, &'static str)> {
    TEKKEN_DIRS
        .iter()
        .copied()
        .find(|(d, _)| s.starts_with(d) && !s[d.len()..].starts_with(|c: char| c.is_ascii_alphabetic()))
}

/// Próximo pedaço na notação do Tekken. Palavras param no ponto (`ZEN.` e depois `u+1`).
fn next_tekken_token(rest: &str, n: &Notation, after_dir: bool) -> (Token, usize) {
    let tok = |kind, value: &str| Token { kind, value: value.to_string(), arrow: String::new() };
    // `d/f+1`: o + entre a direção e o botão só junta os dois
    if after_dir && rest.starts_with('+') {
        return (tok(TokenKind::Sep, "+"), 1);
    }
    // `df+1:4`: o segundo botão no frame exato (just frame)
    if rest.starts_with(':') {
        return (tok(TokenKind::Sep, ":"), 1);
    }
    if let Some(s) = first_of(rest, &SEPS) {
        return (tok(TokenKind::Sep, s), s.len());
    }
    let letters: usize = rest.chars().take_while(|c| c.is_ascii_alphabetic()).count();
    // `ZEN.`, `FC.`, `H.`: postura ou estado antes do golpe, mesmo quando o nome também é mecânica
    if letters > 0 && rest[letters..].starts_with('.') {
        return (tok(TokenKind::Text, &rest[..=letters]), letters + 1);
    }
    // `WR` não pode comer o começo de `WRA`
    let whole = |m: &str| {
        !(m.ends_with(|c: char| c.is_ascii_alphabetic())
            && rest[m.len()..].starts_with(|c: char| c.is_ascii_alphabetic()))
    };
    if let Some(m) = n.mechanics.iter().copied().find(|m| rest.starts_with(m) && whole(m)) {
        return (tok(TokenKind::Text, m), m.len());
    }
    if let Some(b) = first_of(rest, n.buttons) {
        return (tok(TokenKind::Button, b), b.len());
    }
    if let Some((d, arrow)) = tekken_dir(rest) {
        return (Token { kind: TokenKind::Dir, value: d.into(), arrow: arrow.into() }, d.len());
    }
    let letters: usize = rest
        .chars()
        .take_while(|c| c.is_ascii_alphabetic() || ('\u{C0}'..='\u{FA}').contains(c))
        .map(char::len_utf8)
        .sum();
    let n = match letters {
        0 => rest.chars().next().map_or(0, char::len_utf8),
        l if rest[l..].starts_with('.') => l + 1,
        l => l,
    };
    (tok(TokenKind::Text, &rest[..n]), n)
}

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

fn next_token(rest: &str, n: &Notation) -> (Token, usize) {
    let tok = |kind, value: &str| Token { kind, value: value.to_string(), arrow: String::new() };
    if let Some(s) = first_of(rest, &SEPS) {
        return (tok(TokenKind::Sep, s), s.len());
    }
    if let Some(m) = first_of(rest, n.mechanics) {
        return (tok(TokenKind::Text, m), m.len());
    }
    if let Some(spin) = first_of(rest, &["360", "720"]) {
        return (Token { kind: TokenKind::Dir, value: spin.into(), arrow: format!("{spin}°") }, spin.len());
    }
    if let Some(n) = dir_len(rest) {
        let value = &rest[..n];
        return (Token { kind: TokenKind::Dir, value: value.into(), arrow: dir_to_arrow(value) }, n);
    }
    if let Some(b) = first_of(rest, n.buttons) {
        return (tok(TokenKind::Button, b), b.len());
    }
    let word: usize = rest.chars().take_while(|c| is_word(*c)).map(char::len_utf8).sum();
    let n = if word > 0 { word } else { rest.chars().next().map_or(0, char::len_utf8) };
    (tok(TokenKind::Text, &rest[..n]), n)
}

/// Tokens na notação do Street Fighter 6.
pub fn tokenize(input: &str) -> Vec<Token> {
    tokenize_with(input, &SF6)
}

pub fn tokenize_with(input: &str, notation: &Notation) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut rest = input.trim();
    while !rest.is_empty() {
        let (token, n) = match notation.style {
            Style::Numpad => next_token(rest, notation),
            Style::Tekken => {
                // o + também junta meia-lua (`qcf+1`) e golpes ao levantar (`ws+1`) ao botão
                let after_dir = tokens.last().is_some_and(|t| {
                    t.kind == TokenKind::Dir
                        || (t.kind == TokenKind::Text
                            && ["qcf", "qcb", "hcf", "hcb", "ws", "wr", "ss", "WS", "SS"].contains(&t.value.as_str()))
                });
                next_tekken_token(rest, notation, after_dir)
            }
        };
        // o + que junta direção e botão não aparece
        if !(token.kind == TokenKind::Sep && token.value == "+") {
            tokens.push(token);
        }
        rest = rest[n..].trim_start();
    }
    tokens
}

/// Converte a notação numérica em setas legíveis, ex.: "236HP" → "↓↘→ HP".
pub fn to_arrows(input: &str) -> String {
    to_arrows_with(input, &SF6)
}

pub fn to_arrows_with(input: &str, notation: &Notation) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut glue = false;
    for t in tokenize_with(input, notation) {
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
