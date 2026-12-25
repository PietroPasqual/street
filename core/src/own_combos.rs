//! Os combos que a pessoa escreve: validação, arquivo para compartilhar e a forma que o resto do app já conhece.
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::backup::BACKUP_APP;
use crate::data::{Combo, Resource, content_for, slug};
use crate::games::{GAMES, Game};
use crate::input::layout::Layout;
use crate::input::{blazblue, granblue, xko};
use crate::notation::{Notation, TokenKind, tokenize_with};
use crate::text::clean_line;

pub const OWN_KEY: &str = "hitconfirm:combos";
/// Começo do id de todo combo próprio: nenhum lutador se chama assim.
pub const OWN_PREFIX: &str = "meu-";
pub const MAX_OWN: usize = 200;
pub const MAX_NAME: usize = 60;
pub const MAX_INPUT: usize = 160;
pub const MAX_TIP: usize = 240;
/// Golpes num combo.
pub const MAX_STEPS: usize = 30;
/// Tetos do arquivo importado.
pub const MAX_FILE_BYTES: usize = 64 * 1024;
pub const MAX_FILE_ITEMS: usize = 100;
const FILE_TYPE: &str = "combos";
const FILE_VERSION: u64 = 1;

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct OwnCombo {
    #[serde(default)]
    pub id: String,
    pub game: String,
    pub fighter: String,
    pub name: String,
    pub input: String,
    /// A versão no controle simplificado, se a pessoa a escreveu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modern: Option<String>,
    pub difficulty: u8,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tip: String,
}

fn game_of(id: &str) -> Option<&'static Game> {
    GAMES.iter().find(|g| g.available && g.id == id)
}

/// As palavras e os movimentos que o app já escreve em cada jogo: o que ficar fora disso é erro de digitação.
fn known_words(game: &'static Game, modern: bool) -> &'static HashSet<String> {
    static KNOWN: OnceLock<HashMap<(&'static str, bool), HashSet<String>>> = OnceLock::new();
    let all = KNOWN.get_or_init(|| {
        let read = |g: &'static Game, modern: bool| {
            let content = content_for(g.id);
            let notation = notation_of(g, modern);
            let combos = content.all_combos().iter().map(|c| &c.combo);
            let inputs: Vec<&str> = if modern {
                combos.filter_map(|c| c.modern_input.as_deref()).collect()
            } else {
                let moves = content.characters().iter().flat_map(|c| c.specials.iter().chain(&c.supers));
                combos.map(|c| c.input.as_str()).chain(moves.map(|m| m.input.as_str())).collect()
            };
            let words = inputs.into_iter().flat_map(|input| tokenize_with(input, notation));
            let words = words.filter(|t| matches!(t.kind, TokenKind::Dir | TokenKind::Text)).map(|t| t.value);
            let simple = ('1'..='9').map(String::from);
            words.chain(notation.mechanics.iter().map(|m| (*m).to_owned())).chain(simple).collect()
        };
        GAMES.iter().flat_map(|g| [false, true].map(|modern| ((g.id, modern), read(g, modern)))).collect()
    });
    &all[&(game.id, modern)]
}

fn notation_of(game: &'static Game, modern: bool) -> &'static Notation {
    if modern { game.modern_notation } else { game.notation }
}

/// Quem digita tudo em minúsculas ("2mk > 236hp") quis dizer os botões.
fn upper_buttons(text: &str) -> String {
    let words = [("J.", "j."), ("DL.", "dl."), ("C.", "c."), ("F.", "f."), ("XX", "xx")];
    words.iter().fold(text.to_uppercase(), |t, (upper, right)| t.replace(upper, right))
}

/// Confere um comando na notação do jogo e o devolve arrumado. Vale para um golpe só ou para um combo.
pub fn check_command(game_id: &str, text: &str, modern: bool, max: usize) -> Result<String, String> {
    let as_typed = read_command(game_id, text, modern, max);
    if as_typed.is_err() && game_id != "tekken8" {
        // no Tekken a maiúscula muda a direção; nos outros, o erro mostrado é o do que foi digitado
        if let Ok(fixed) = read_command(game_id, &upper_buttons(text), modern, max) {
            return Ok(fixed);
        }
    }
    as_typed
}

fn read_command(game_id: &str, text: &str, modern: bool, max: usize) -> Result<String, String> {
    let game = game_of(game_id).ok_or("Esse jogo não existe no app.")?;
    if modern && !game.has_modern {
        return Err(format!("O {} não tem controle simplificado.", game.name));
    }
    let text = clean_line(text, max + 1);
    if text.is_empty() {
        return Err("Escreva o comando.".to_owned());
    }
    if text.chars().count() > max {
        return Err(format!("O comando passa de {max} letras."));
    }
    let tokens = tokenize_with(&text, notation_of(game, modern));
    let known = known_words(game, modern);
    if let Some(odd) =
        tokens.iter().find(|t| matches!(t.kind, TokenKind::Dir | TokenKind::Text) && !known.contains(&t.value))
    {
        let control = if modern { game.modern_label } else { "Clássico" };
        let of = if game.has_modern { format!("{} ({control})", game.short) } else { game.short.to_owned() };
        return Err(format!("Não reconheço “{}” nos comandos do {of}.", odd.value));
    }
    let sep = |t: Option<&crate::notation::Token>| t.is_some_and(|t| t.kind == TokenKind::Sep);
    if sep(tokens.first()) || sep(tokens.last()) || tokens.windows(2).any(|w| sep(w.first()) && sep(w.last())) {
        return Err("Falta um golpe ao lado de um dos sinais > , ou ~.".to_owned());
    }
    if tokens.iter().filter(|t| t.kind == TokenKind::Sep).count() >= MAX_STEPS {
        return Err(format!("O combo passa de {MAX_STEPS} golpes."));
    }
    Ok(text)
}

impl OwnCombo {
    /// Confere cada campo e devolve o combo arrumado, ou o que está errado em palavras.
    pub fn checked(self) -> Result<OwnCombo, String> {
        let game = game_of(&self.game).ok_or("Esse jogo não existe no app.")?;
        if content_for(game.id).get_character(&self.fighter).is_none() {
            return Err(format!("Esse lutador não está no {}.", game.name));
        }
        let name = clean_line(&self.name, MAX_NAME);
        if name.is_empty() {
            return Err("Dê um nome ao combo.".to_owned());
        }
        let input = check_command(game.id, &self.input, false, MAX_INPUT)?;
        if !has_button(&input, game.notation) {
            return Err("O combo precisa de pelo menos um botão.".to_owned());
        }
        let modern = match self.modern.as_deref().map(str::trim) {
            None | Some("") => None,
            Some(text) => {
                let text = check_command(game.id, text, true, MAX_INPUT)?;
                if !has_button(&text, game.modern_notation) {
                    return Err(format!("A versão {} precisa de pelo menos um botão.", game.modern_label));
                }
                Some(text)
            }
        };
        if !(1..=3).contains(&self.difficulty) {
            return Err("A dificuldade vai de 1 a 3.".to_owned());
        }
        Ok(OwnCombo { name, input, modern, tip: clean_line(&self.tip, MAX_TIP), ..self })
    }

    /// Duas rotas com os mesmos golpes são a mesma, com o nome que tiverem.
    fn same_route(&self, other: &OwnCombo) -> bool {
        let route = |c: &OwnCombo| c.input.split_whitespace().collect::<String>();
        (&self.game, &self.fighter) == (&other.game, &other.fighter) && route(self) == route(other)
    }

    fn resource(&self) -> Resource {
        let Some(game) = game_of(&self.game) else { return Resource::Nenhum };
        let has = |list: &[&str]| tokenize_with(&self.input, game.notation).iter().any(|t| list.contains(&&*t.value));
        match game.id {
            "sf6" if has(&["SA1", "SA2", "SA3", "CA", "236236", "214214", "720"]) => Resource::Super,
            "sf6" if has(&["DR", "DRC", "DI", "OD", "PP", "KK"]) => Resource::Drive,
            "ggst" if has(&["RC", "RRC", "PRC", "BRC", "YRC", "632146", "236236", "214214"]) => Resource::Tension,
            "gbvsr" => granblue::resource(&self.input),
            "2xko" => xko::resource(&self.input),
            "bbcf" => blazblue::resource(content_for(game.id).get_character(&self.fighter), &self.input),
            "tekken8" if has(&["H!", "HB!", "H."]) => Resource::Heat,
            _ => Resource::Nenhum,
        }
    }

    /// Na forma dos combos do app. O texto fica na memória até o app fechar, uma vez por versão do combo.
    fn as_combo(&self) -> &'static Combo {
        static SHAPES: OnceLock<Mutex<HashMap<OwnCombo, &'static Combo>>> = OnceLock::new();
        let mut shapes = SHAPES.get_or_init(Mutex::default).lock().unwrap_or_else(|e| e.into_inner());
        shapes.entry(self.clone()).or_insert_with(|| {
            Box::leak(Box::new(Combo {
                id: self.id.clone(),
                name: self.name.clone(),
                input: self.input.clone(),
                modern_input: self.modern.clone(),
                modern_missing: vec![],
                difficulty: self.difficulty,
                resource: self.resource(),
                damage: None,
                modern_damage: None,
                position: None,
                tip: self.tip.clone(),
                review: None,
                situation: None,
                when: None,
            }))
        })
    }
}

fn has_button(input: &str, notation: &Notation) -> bool {
    tokenize_with(input, notation).iter().any(|t| t.kind == TokenKind::Button)
}

pub fn is_own(combo_id: &str) -> bool {
    combo_id.starts_with(OWN_PREFIX)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OwnCombos {
    list: Vec<OwnCombo>,
}

/// O que um arquivo importado trouxe.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Imported {
    pub added: Vec<OwnCombo>,
    /// Quantos já existiam.
    pub repeated: usize,
    /// Por que cada um dos outros ficou de fora.
    pub refused: Vec<String>,
}

impl OwnCombos {
    /// Lê o texto salvo; o combo com registro estragado sai sozinho.
    pub fn load(raw: Option<&str>) -> OwnCombos {
        let data = raw.and_then(|r| serde_json::from_str::<Value>(r).ok());
        let items = data.as_ref().and_then(|d| d.get("combos")).and_then(Value::as_array);
        let mut out = OwnCombos::default();
        for item in items.into_iter().flatten().take(MAX_OWN) {
            let Ok(combo) = OwnCombo::deserialize(item) else { continue };
            let Ok(combo) = combo.checked() else { continue };
            let sane = is_own(&combo.id) && combo.id.len() <= 80 && slug(&combo.id) == combo.id;
            if sane && out.list.iter().all(|c| c.id != combo.id) {
                out.list.push(combo);
            }
        }
        out
    }

    pub fn save(&self) -> String {
        json!({ "combos": self.list }).to_string()
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn get(&self, id: &str) -> Option<&OwnCombo> {
        self.list.iter().find(|c| c.id == id)
    }

    /// O lutador e o combo, na forma dos combos do app.
    pub fn find(&self, game: &str, id: &str) -> Option<(&str, &'static Combo)> {
        self.get(id).filter(|c| c.game == game).map(|c| (c.fighter.as_str(), c.as_combo()))
    }

    /// Os combos de um lutador, na ordem em que foram escritos.
    pub fn of(&self, game: &str, fighter: &str) -> Vec<&'static Combo> {
        self.list.iter().filter(|c| c.game == game && c.fighter == fighter).map(OwnCombo::as_combo).collect()
    }

    /// Os combos de um jogo, com o id do lutador.
    pub fn in_game(&self, game: &str) -> Vec<(&str, &'static Combo)> {
        self.list.iter().filter(|c| c.game == game).map(|c| (c.fighter.as_str(), c.as_combo())).collect()
    }

    fn fresh_id(&self, combo: &OwnCombo) -> String {
        let name: String = slug(&combo.name).chars().take(30).collect();
        let base = slug(&format!("{OWN_PREFIX}{}-{}-{name}", combo.game, combo.fighter));
        let free = |id: &String| self.get(id).is_none();
        if free(&base) {
            return base;
        }
        (2..).map(|n| format!("{base}-{n}")).find(free).unwrap_or(base)
    }

    /// Guarda um combo novo (sem id) ou o que mudou num já guardado. Devolve o id.
    pub fn put(&mut self, combo: OwnCombo) -> Result<String, String> {
        let mut combo = combo.checked()?;
        // só ao guardar: um combo já salvo não some por causa do teto
        if Layout::of(&combo.game).parse_plain(&combo.input).len() > MAX_STEPS {
            return Err(format!("O combo passa de {MAX_STEPS} golpes."));
        }
        if let Some(same) = self.list.iter().find(|c| c.id != combo.id && c.same_route(&combo)) {
            return Err(format!("Você já tem essa rota: “{}”.", same.name));
        }
        if let Some(old) = self.list.iter_mut().find(|c| c.id == combo.id) {
            *old = combo.clone();
            return Ok(combo.id);
        }
        if self.list.len() >= MAX_OWN {
            return Err(format!("Cabem {MAX_OWN} combos seus. Apague um para guardar outro."));
        }
        combo.id = self.fresh_id(&combo);
        self.list.push(combo.clone());
        Ok(combo.id)
    }

    pub fn remove(&mut self, id: &str) {
        self.list.retain(|c| c.id != id);
    }

    /// O arquivo para compartilhar, com os combos de um lutador. O id fica de fora: quem importa ganha outro.
    pub fn export(&self, game: &str, fighter: &str) -> String {
        let combos: Vec<Value> = self
            .list
            .iter()
            .filter(|c| c.game == game && c.fighter == fighter)
            .filter_map(|c| {
                let mut v = serde_json::to_value(c).ok()?;
                v.as_object_mut()?.remove("id");
                Some(v)
            })
            .collect();
        let out = json!({ "app": BACKUP_APP, "type": FILE_TYPE, "version": FILE_VERSION, "combos": combos });
        serde_json::to_string_pretty(&out).unwrap_or_default()
    }

    /// Lê um arquivo compartilhado e guarda o que servir. Nada do arquivo entra sem passar por [`OwnCombo::checked`].
    pub fn import(&mut self, text: &str) -> Result<Imported, String> {
        if text.len() > MAX_FILE_BYTES {
            return Err(too_big());
        }
        let not_ours = || "Esse arquivo não é de combos do Hit Confirm.".to_owned();
        let v: Value = serde_json::from_str(text).map_err(|_| not_ours())?;
        let field = |k: &str| v.get(k).and_then(Value::as_str);
        if field("app") != Some(BACKUP_APP) || field("type") != Some(FILE_TYPE) {
            return Err(not_ours());
        }
        if v.get("version").and_then(Value::as_u64).is_none_or(|n| n > FILE_VERSION) {
            return Err("Esse arquivo é de uma versão mais nova do Hit Confirm. Atualize o app e tente de novo.".into());
        }
        let items = v.get("combos").and_then(Value::as_array).ok_or_else(not_ours)?;
        if items.is_empty() {
            return Err("O arquivo não tem nenhum combo.".to_owned());
        }
        if items.len() > MAX_FILE_ITEMS {
            return Err(format!("O arquivo tem {} combos. O limite é {MAX_FILE_ITEMS}.", items.len()));
        }
        let mut out = Imported::default();
        for (i, item) in items.iter().enumerate() {
            let name = clean_line(item.get("name").and_then(Value::as_str).unwrap_or_default(), MAX_NAME);
            let who = if name.is_empty() { format!("Combo {}", i + 1) } else { format!("“{name}”") };
            let read =
                OwnCombo::deserialize(item).map_err(|_| "Falta um campo, ou ele está no formato errado.".to_owned());
            match read.and_then(|c| OwnCombo { id: String::new(), ..c }.checked()) {
                Ok(c) if self.list.iter().any(|x| x.same_route(&c)) => out.repeated += 1,
                Ok(c) => match self.put(c) {
                    Ok(id) => out.added.extend(self.get(&id).cloned()),
                    Err(e) => out.refused.push(format!("{who}: {e}")),
                },
                Err(e) => out.refused.push(format!("{who}: {e}")),
            }
        }
        Ok(out)
    }
}

pub fn too_big() -> String {
    format!("O arquivo passa de {} KB, o limite para combos.", MAX_FILE_BYTES / 1024)
}
