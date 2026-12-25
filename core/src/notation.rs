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
    mechanics: &["SA1", "SA2", "SA3", "CA", "DRC", "DR", "DI", "DP", "OD", "PC", "TC", "j.", "dl."],
};

/// Street Fighter 6 no controle Moderno: L, M, H, SP (Especial) e modificador Auto.
pub const SF6_MODERN: Notation = Notation {
    style: Style::Numpad,
    buttons: &["SP", "L", "M", "H"],
    mechanics: &["Auto", "SA1", "SA2", "SA3", "CA", "DRC", "DR", "DI", "DP", "OD", "PC", "TC", "HJC", "j.", "dl."],
};

/// Guilty Gear -Strive-: P, K, S, H (Heavy Slash) e D (Dust), mais os Roman Cancels e os prefixos de posição.
pub const GGST: Notation = Notation {
    style: Style::Numpad,
    buttons: &["P", "K", "S", "H", "D"],
    mechanics: &["YRC", "PRC", "RRC", "BRC", "RC", "FD", "WA", "DS", "IAD", "hjc", "jc", "j.", "c.", "f.", "dl.", "dc"],
};

/// Guilty Gear -Strive- no modo NEXUS (Ver. 2.04): L, M, H, SP (Especial) e D (Dust).
pub const GGST_NEXUS: Notation = Notation {
    style: Style::Numpad,
    buttons: &["SP", "L", "M", "H", "D"],
    mechanics: &["YRC", "PRC", "RRC", "BRC", "RC", "FD", "DS", "IAD", "hjc", "jc", "j.", "c.", "f.", "dl.", "dc"],
};

/// Granblue Fantasy Versus: Rising: L, M, H, U (golpe único) e S (Skill). RS e RC são o Raging Strike e o Raging Chain.
pub const GBVSR: Notation = Notation {
    style: Style::Numpad,
    buttons: &["L", "M", "H", "U", "S"],
    mechanics: &["RS", "RC", "hjc", "jc", "j.", "c.", "f.", "dl."],
};

/// 2XKO: L, M e H são os golpes, S1 e S2 os especiais e T o parceiro. Os Supers e o agarrão são dois botões juntos, e
/// o app escreve o nome deles. `!` é o golpe que usa o que o campeão já deixou na tela, como a lanterna ou o tentáculo.
pub const XKO: Notation = Notation {
    style: Style::Numpad,
    buttons: &["S1", "S2", "L", "M", "H", "T"],
    mechanics: &["Super1", "Super2", "Ultimate", "Throw", "OTG", "CH", "jc", "sj", "j.", "dl."],
};

/// BlazBlue: Central Fiction: A, B e C são os golpes e D o Drive. Rapid Cancel, Crush Trigger, Overdrive, Exceed Accel e o
/// agarrão são botões juntos, e o app escreve o nome deles. `tk.` é o golpe feito rente ao chão.
pub const BBCF: Notation = Notation {
    style: Style::Numpad,
    buttons: &["A", "B", "C", "D"],
    mechanics: &["Throw", "whiff", "RC", "CT", "OD", "EA", "CH", "FC", "OTG", "IAD", "hjc", "jc", "tk.", "j.", "dl."],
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

/// O que liga um golpe ao próximo. O mesmo sinal muda de sentido conforme o jogo: no Tekken `>` só separa os golpes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Link {
    /// O próximo golpe interrompe este.
    Cancel,
    /// Este golpe termina antes de o próximo sair.
    Link,
    /// Um botão logo depois do outro.
    Chain,
    /// Próximo golpe do combo, no Tekken.
    Next,
    /// Próximo botão da mesma sequência, no Tekken.
    Same,
    /// Próximo botão no frame exato.
    Exact,
}

impl Link {
    pub const ALL: [Link; 6] = [Link::Cancel, Link::Link, Link::Chain, Link::Next, Link::Same, Link::Exact];

    pub fn id(self) -> &'static str {
        match self {
            Link::Cancel => "cancel",
            Link::Link => "link",
            Link::Chain => "chain",
            Link::Next => "next",
            Link::Same => "same",
            Link::Exact => "exact",
        }
    }

    /// Lido entre os dois golpes por quem usa leitor de tela.
    pub fn label(self) -> &'static str {
        match self {
            Link::Cancel => "cancela em",
            Link::Link => "link para",
            Link::Chain => "emendado em",
            Link::Next => "depois",
            Link::Same => "em sequência",
            Link::Exact => "no frame exato",
        }
    }

    pub fn meaning(self) -> &'static str {
        match self {
            Link::Cancel => "Cancele: aperte o próximo golpe enquanto este ainda acerta.",
            Link::Link => "Link: espere este golpe terminar e aperte o próximo no tempo certo.",
            Link::Chain => "Emende: aperte o próximo logo em seguida, sem pausa.",
            Link::Next => "Próximo golpe: termine este e comece o outro.",
            Link::Same => "Mesma sequência: o próximo botão sai logo depois deste.",
            Link::Exact => "Just frame: aperte o próximo botão no frame exato.",
        }
    }
}

/// Família de uma palavra da notação, que define a placa em que ela aparece.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WordTone {
    Plain,
    /// Mecânica que estende o combo: Drive Rush, Roman Cancel, Tornado.
    Drive,
    /// O que gasta a barra grande: Super Art, Heat, Rage.
    Super,
    /// Tipo de acerto que o combo pede: Counter Hit, Punish Counter.
    Counter,
    /// Espere um pouco antes do próximo golpe.
    Delay,
}

impl Notation {
    /// Os sinais de ligação que a comunidade do jogo escreve, na ordem da legenda.
    pub fn link_signs(&self) -> &'static [&'static str] {
        if self.style == Style::Tekken { &[">", ",", "~", ":"] } else { &[">", ",", "~"] }
    }

    pub fn link(&self, sep: &str) -> Link {
        match (self.style, sep) {
            (_, "~") => Link::Chain,
            (_, ":") => Link::Exact,
            (Style::Tekken, ",") => Link::Same,
            (Style::Tekken, _) => Link::Next,
            (Style::Numpad, ",") => Link::Link,
            (Style::Numpad, _) => Link::Cancel,
        }
    }

    pub fn word_tone(&self, word: &str) -> WordTone {
        let tekken = self.style == Style::Tekken;
        match word {
            "dl." => WordTone::Delay,
            "CH" | "PC" | "CL" | "FC" if !(tekken && word == "FC") => WordTone::Counter,
            "SA1" | "SA2" | "SA3" | "CA" | "Super1" | "Super2" | "Ultimate" => WordTone::Super,
            "H." | "H!" | "HB!" | "R." if tekken => WordTone::Super,
            "EA" => WordTone::Super,
            "DR" | "DRC" | "DI" | "DP" | "YRC" | "PRC" | "RRC" | "BRC" | "RC" | "RS" | "CT" | "OD" if !tekken => {
                WordTone::Drive
            }
            _ if tekken && word.ends_with('!') => WordTone::Drive,
            _ => WordTone::Plain,
        }
    }
}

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

/// Como desenhar um pedaço de direção no modo de setas: um movimento inteiro (meia-lua, meia-volta,
/// Shoryuken, giro) vira um desenho só; o resto fica em setas soltas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Motion {
    /// Movimento que gira de `from` até `to`, em graus da tela (0 = frente, 90 = baixo, 180 = trás, 270 = cima).
    /// `clockwise` é o sentido em que o ângulo cresce (de frente para baixo).
    Arc { from: u16, to: u16, clockwise: bool },
    /// Shoryuken: frente, baixo, diagonal baixo-frente (`623`); `back` é o espelhado (`421`).
    Dragon { back: bool },
    /// Giro completo do 360 (`turns` = 1) ou do 720 (`turns` = 2).
    Spin { turns: u8 },
    /// Setas soltas (e o que não é direção, como os colchetes da carga).
    Arrows(String),
}

/// Um pedaço desenhado e os números que ele representa (`236`, `[4]`...).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MotionPart {
    pub motion: Motion,
    pub digits: String,
}

/// Ângulo de tela de uma direção do numpad (0 = frente, 90 = baixo); o neutro e o resto não têm.
pub fn heading(d: char) -> Option<u16> {
    Some(match d {
        '6' => 0,
        '3' => 45,
        '2' => 90,
        '1' => 135,
        '4' => 180,
        '7' => 225,
        '8' => 270,
        '9' => 315,
        _ => return None,
    })
}

/// +1 se `b` vem 45° depois de `a` no sentido horário, -1 no anti-horário, 0 se não é vizinho.
fn turn(a: char, b: char) -> i8 {
    match (heading(a), heading(b)) {
        (Some(x), Some(y)) => match (y + 360 - x) % 360 {
            45 => 1,
            315 => -1,
            _ => 0,
        },
        _ => 0,
    }
}

/// Nome do movimento, para a legenda e o leitor de tela.
pub fn motion_name(digits: &str) -> Option<&'static str> {
    Some(match digits {
        "236" | "qcf" => "Meia-lua para frente",
        "214" | "qcb" => "Meia-lua para trás",
        "41236" | "hcf" => "Meia-volta para frente",
        "63214" | "hcb" => "Meia-volta para trás",
        "623" => "Shoryuken",
        "421" => "Shoryuken para trás",
        "360" => "Giro completo",
        "720" => "Dois giros completos",
        _ => return None,
    })
}

/// Movimento escrito por extenso no Tekken (`qcf`, `hcb`...), com os números dele.
pub fn word_motion(word: &str) -> Option<MotionPart> {
    let digits = match word {
        "qcf" => "236",
        "qcb" => "214",
        "hcf" => "41236",
        "hcb" => "63214",
        _ => return None,
    };
    motions(digits).into_iter().next().map(|p| MotionPart { digits: word.into(), ..p })
}

/// Separa uma direção do numpad em desenhos: `236236` vira duas meias-luas, `632146` uma meia-volta e uma seta.
/// Só giros de 90° ou mais (três direções vizinhas seguidas, no mesmo sentido) viram desenho.
pub fn motions(value: &str) -> Vec<MotionPart> {
    let mut parts: Vec<MotionPart> = Vec::new();
    let push_arrows = |parts: &mut Vec<MotionPart>, digits: &str| {
        let arrows = dir_to_arrow(digits);
        match parts.last_mut() {
            Some(MotionPart { motion: Motion::Arrows(a), digits: d }) => {
                a.push_str(&arrows);
                d.push_str(digits);
            }
            _ => parts.push(MotionPart { motion: Motion::Arrows(arrows), digits: digits.into() }),
        }
    };
    let spin = match value {
        "360" => Some(1),
        "720" => Some(2),
        _ => None,
    };
    if let Some(turns) = spin {
        return vec![MotionPart { motion: Motion::Spin { turns }, digits: value.into() }];
    }
    let chars: Vec<char> = value.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let rest: String = chars[i..].iter().collect();
        if rest.starts_with("623") || rest.starts_with("421") {
            let back = rest.starts_with("421");
            parts.push(MotionPart { motion: Motion::Dragon { back }, digits: rest[..3].into() });
            i += 3;
            continue;
        }
        let dir = if i + 1 < chars.len() { turn(chars[i], chars[i + 1]) } else { 0 };
        let mut j = i + 1;
        while dir != 0 && j < chars.len() && turn(chars[j - 1], chars[j]) == dir {
            j += 1;
        }
        if j - i >= 3 {
            let (from, to) = (heading(chars[i]).unwrap_or(0), heading(chars[j - 1]).unwrap_or(0));
            let digits: String = chars[i..j].iter().collect();
            parts.push(MotionPart { motion: Motion::Arc { from, to, clockwise: dir > 0 }, digits });
            i = j;
        } else {
            push_arrows(&mut parts, &chars[i].to_string());
            i += 1;
        }
    }
    parts
}
