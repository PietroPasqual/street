//! Fichas de matchup: lembretes, respostas aos golpes do rival e replays, por par (meu lutador, rival).
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::text::clean_line;

pub const SHEETS_KEY: &str = "hitconfirm:fichas";
/// Mais que isso ninguém relê antes de uma luta.
pub const MAX_REMINDERS: usize = 5;
pub const MAX_ANSWERS: usize = 12;
pub const MAX_REPLAYS: usize = 12;
pub const MAX_SHEETS: usize = 300;
pub const MAX_LINE: usize = 140;
/// Um golpe ou uma sequência curta.
pub const MAX_COMMAND: usize = 40;

/// De quem é a ficha. Sem rival, ela vale para qualquer luta com o lutador.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Pair {
    pub game: String,
    pub me: String,
    pub rival: String,
}

impl Pair {
    pub fn new(game: &str, me: &str, rival: &str) -> Pair {
        Pair { game: game.to_owned(), me: me.to_owned(), rival: rival.to_owned() }
    }

    fn key(&self) -> String {
        format!("{}/{}/{}", self.game, self.me, self.rival)
    }

    fn from_key(key: &str) -> Option<Pair> {
        let mut parts = key.split('/');
        let pair = Pair::new(parts.next()?, parts.next()?, parts.next()?);
        let id = |s: &str| s.len() <= 40 && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        let sane = parts.next().is_none()
            && [&pair.game, &pair.me, &pair.rival].iter().all(|s| id(s))
            && !pair.game.is_empty()
            && !pair.me.is_empty();
        sane.then_some(pair)
    }
}

/// Golpe do rival e a sua resposta.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    pub theirs: String,
    pub mine: String,
    /// A resposta está nos botões do controle simplificado?
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub modern: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// Código de replay do CFN, para digitar no jogo.
    Cfn(String),
    /// Só o id do vídeo: o endereço é sempre montado pelo app.
    Youtube(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Replay {
    #[serde(flatten)]
    pub source: Source,
    /// O momento, em segundos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<u32>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Sheet {
    pub reminders: Vec<String>,
    pub answers: Vec<Answer>,
    pub replays: Vec<Replay>,
}

impl Sheet {
    pub fn is_empty(&self) -> bool {
        self.reminders.is_empty() && self.answers.is_empty() && self.replays.is_empty()
    }

    /// Lê uma ficha guardada; a linha estragada sai sozinha.
    fn read(v: &Value) -> Sheet {
        fn list<T: for<'a> Deserialize<'a>>(v: &Value, key: &str) -> Vec<T> {
            let items = v.get(key).and_then(Value::as_array);
            items.into_iter().flatten().filter_map(|x| T::deserialize(x).ok()).collect()
        }
        Sheet { reminders: list(v, "reminders"), answers: list(v, "answers"), replays: list(v, "replays") }.cleaned()
    }

    fn cleaned(self) -> Sheet {
        let mut reminders: Vec<String> = self.reminders.iter().map(|r| clean_line(r, MAX_LINE)).collect();
        reminders.retain(|r| !r.is_empty());
        reminders.truncate(MAX_REMINDERS);
        let mut answers: Vec<Answer> = self
            .answers
            .into_iter()
            .map(|a| Answer {
                theirs: clean_line(&a.theirs, MAX_COMMAND),
                mine: clean_line(&a.mine, MAX_COMMAND),
                note: clean_line(&a.note, MAX_LINE),
                modern: a.modern,
            })
            .filter(|a| !a.theirs.is_empty() && !a.mine.is_empty())
            .collect();
        answers.truncate(MAX_ANSWERS);
        let mut replays: Vec<Replay> = self
            .replays
            .into_iter()
            .filter(|r| match &r.source {
                Source::Cfn(code) => is_cfn(code),
                Source::Youtube(id) => is_video_id(id),
            })
            .map(|r| Replay { at: r.at.filter(|&s| s < MAX_SECONDS), note: clean_line(&r.note, MAX_LINE), ..r })
            .collect();
        replays.truncate(MAX_REPLAYS);
        Sheet { reminders, answers, replays }
    }
}

/// As fichas guardadas. Cada uma só é lida quando alguém a abre.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sheets {
    raw: BTreeMap<String, Value>,
}

impl Sheets {
    pub fn load(raw: Option<&str>) -> Sheets {
        let data = raw.and_then(|r| serde_json::from_str::<Value>(r).ok());
        let Some(Value::Object(sheets)) = data.and_then(|mut d| d.get_mut("sheets").map(Value::take)) else {
            return Sheets::default();
        };
        let sane = sheets.into_iter().filter(|(key, _)| Pair::from_key(key).is_some());
        Sheets { raw: sane.take(MAX_SHEETS).collect() }
    }

    pub fn save(&self) -> String {
        json!({ "sheets": self.raw }).to_string()
    }

    pub fn open(&self, pair: &Pair) -> Sheet {
        self.raw.get(&pair.key()).map(Sheet::read).unwrap_or_default()
    }

    /// Guarda a ficha; vazia, ela sai da lista. `false` quando não cabe mais uma.
    pub fn put(&mut self, pair: &Pair, sheet: Sheet) -> bool {
        let sheet = sheet.cleaned();
        let key = pair.key();
        if sheet.is_empty() {
            self.raw.remove(&key);
            return true;
        }
        if !self.raw.contains_key(&key) && self.raw.len() >= MAX_SHEETS {
            return false;
        }
        self.raw.insert(key, serde_json::to_value(sheet).unwrap_or_default());
        true
    }

    /// Os pares com ficha num jogo.
    pub fn pairs(&self, game: &str) -> Vec<Pair> {
        self.raw.keys().filter_map(|k| Pair::from_key(k)).filter(|p| p.game == game).collect()
    }

    pub fn len(&self) -> usize {
        self.raw.len()
    }

    pub fn is_empty(&self) -> bool {
        self.raw.is_empty()
    }
}

/// Um vídeo não passa disso (100 horas).
const MAX_SECONDS: u32 = 360_000;

fn is_cfn(code: &str) -> bool {
    code.len() == 9 && code.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
}

pub fn is_video_id(id: &str) -> bool {
    id.len() == 11 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// "04:12" ou "1:02:03" em segundos.
pub fn read_clock(text: &str) -> Option<u32> {
    let parts: Vec<&str> = text.trim().split(':').collect();
    let (&first, rest) = parts.split_first()?;
    let digits = |s: &str, max: usize| (1..=max).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());
    if !(1..=2).contains(&rest.len()) || !digits(first, 3) || !rest.iter().all(|p| digits(p, 2)) {
        return None;
    }
    let mut total: u32 = first.parse().ok()?;
    for p in rest {
        let n: u32 = p.parse().ok().filter(|&n| n < 60)?;
        total = total * 60 + n;
    }
    (total < MAX_SECONDS).then_some(total)
}

pub fn clock_label(at: u32) -> String {
    let (h, m, s) = (at / 3600, at / 60 % 60, at % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m:02}:{s:02}") }
}

/// O `t=` do YouTube: `252`, `252s` ou `1h2m3s`.
fn read_t(text: &str) -> Option<u32> {
    let (mut total, mut n) = (0u32, None::<u32>);
    for c in text.chars() {
        if let Some(d) = c.to_digit(10) {
            n = Some(n.unwrap_or(0).checked_mul(10)?.checked_add(d)?);
            continue;
        }
        let unit = match c {
            'h' => 3600,
            'm' => 60,
            's' => 1,
            _ => return None,
        };
        total = total.checked_add(n.take()?.checked_mul(unit)?)?;
    }
    total.checked_add(n.unwrap_or(0)).filter(|&s| s < MAX_SECONDS)
}

/// Lê o link do vídeo: só `https://` e só o YouTube. Devolve o id e o momento, se o link o traz.
fn read_video(link: &str) -> Result<(String, Option<u32>), String> {
    let only = || "Só abro vídeo do YouTube. Cole o link que começa com https://.".to_owned();
    let rest = link
        .get(..8)
        .filter(|s| s.eq_ignore_ascii_case("https://"))
        .map(|_| &link[8..])
        .ok_or("O link precisa começar com https://.")?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (host, tail) = (rest[..end].to_ascii_lowercase(), rest[end..].split('#').next().unwrap_or_default());
    let (path, query) = tail.split_once('?').unwrap_or((tail, ""));
    let param = |name: &str| query.split('&').find_map(|p| p.split_once('=').filter(|(k, _)| *k == name)).map(|p| p.1);
    let mut parts = path.split('/').filter(|p| !p.is_empty());
    let id = match host.as_str() {
        "youtu.be" => parts.next(),
        "youtube.com" | "www.youtube.com" | "m.youtube.com" => match parts.next() {
            Some("watch") => param("v"),
            Some("shorts" | "live") => parts.next(),
            _ => None,
        },
        _ => return Err(only()),
    };
    let id = id.filter(|id| is_video_id(id)).ok_or("Esse link não é de um vídeo do YouTube.")?;
    Ok((id.to_owned(), param("t").or_else(|| param("start")).and_then(read_t)))
}

/// O que a pessoa digitou para guardar um replay. `cfn`: o jogo usa os códigos do CFN.
pub fn read_replay(source: &str, at: &str, note: &str, cfn: bool) -> Result<Replay, String> {
    let source = source.trim();
    let code = source.to_ascii_uppercase();
    let (source, linked) = if cfn && is_cfn(&code) {
        (Source::Cfn(code), None)
    } else if source.contains([':', '/', '.']) {
        let (id, at) = read_video(source)?;
        (Source::Youtube(id), at)
    } else if cfn {
        return Err("O código do CFN tem 9 letras e números. Para vídeo, cole o link do YouTube.".to_owned());
    } else {
        return Err("Cole o link do YouTube, que começa com https://.".to_owned());
    };
    let at = match at.trim() {
        "" => linked,
        text => Some(read_clock(text).ok_or("Escreva o momento como 04:12 ou 1:02:03.")?),
    };
    Ok(Replay { source, at, note: clean_line(note, MAX_LINE) })
}

/// O endereço do vídeo, montado aqui e nunca copiado do que foi digitado. `None` se o id não for de um vídeo.
pub fn video_url(id: &str, at: Option<u32>) -> Option<String> {
    is_video_id(id).then(|| {
        let t = at.filter(|&s| s < MAX_SECONDS).map(|s| format!("&t={s}s")).unwrap_or_default();
        format!("https://www.youtube.com/watch?v={id}{t}")
    })
}
