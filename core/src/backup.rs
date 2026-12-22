//! Backup do app num JSON só: jogo escolhido, progresso de cada jogo, calibração e preferências.
//! O app é offline e guarda tudo no localStorage; o arquivo serve para formatar o PC ou trocar de máquina.
use serde_json::{Map, Value, json};

use crate::diary::{DIARY_KEY, load_diary};
use crate::games::{GAME_KEY, GAMES, load_game};
use crate::history::{HISTORY_KEY, load_history};
use crate::input::deadzone::{DEADZONE_KEY, load_deadzone, percent};
use crate::input::direction::SocdMode;
use crate::input::layout::Layout;
use crate::own_combos::{OWN_KEY, OwnCombos};
use crate::progress::load_progress;
use crate::sheets::{SHEETS_KEY, Sheets};

pub const BACKUP_APP: &str = "hit-confirm";
pub const BACKUP_VERSION: u64 = 1;
pub use crate::hud::HUD_KEY;

/// Chaves do localStorage que entram no backup.
pub fn backup_keys() -> Vec<&'static str> {
    let mut keys = vec![GAME_KEY];
    for g in &GAMES {
        if !g.progress_key.is_empty() && !keys.contains(&g.progress_key) {
            keys.push(g.progress_key);
        }
    }
    keys.extend([HISTORY_KEY, DIARY_KEY, SHEETS_KEY, OWN_KEY, DEADZONE_KEY, HUD_KEY]);
    keys.extend(GAMES.iter().map(|g| Layout::of(g.id)).flat_map(|l| [l.bindings_key(), l.socd_key()]));
    keys
}

/// Monta o arquivo. Valores que já são JSON entram como objeto (o arquivo fica legível); o resto, como texto.
pub fn make_backup(values: &[(&str, Option<String>)], exported_at: &str) -> String {
    let mut data = Map::new();
    for (key, raw) in values {
        if let Some(raw) = raw {
            let v =
                serde_json::from_str::<Value>(raw).ok().filter(Value::is_object).unwrap_or(Value::String(raw.clone()));
            data.insert((*key).to_owned(), v);
        }
    }
    let out = json!({ "app": BACKUP_APP, "version": BACKUP_VERSION, "exportedAt": exported_at, "data": data });
    serde_json::to_string_pretty(&out).unwrap_or_default()
}

/// Um backup lido e conferido: o que vai para cada chave do localStorage.
#[derive(Clone, Debug, PartialEq)]
pub struct Backup {
    pub exported_at: Option<String>,
    pub entries: Vec<(&'static str, String)>,
}

impl Backup {
    /// O que o backup traz, em frases, para a pessoa confirmar antes de importar.
    pub fn summary(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (key, raw) in &self.entries {
            if *key == GAME_KEY {
                if let Some(g) = load_game(Some(raw)) {
                    out.push(format!("Jogo escolhido: {}", g.name));
                }
            } else if let Some(g) = GAMES.iter().find(|g| g.progress_key == *key) {
                let p = load_progress(Some(raw));
                let n = p.learned.len();
                let combos = if n == 1 { "1 combo aprendido".to_owned() } else { format!("{n} combos aprendidos") };
                let notes_n = p.notes.len();
                if notes_n == 0 {
                    out.push(format!("{}: {combos}", g.name));
                } else {
                    let notes = if notes_n == 1 { "1 nota".to_owned() } else { format!("{notes_n} notas") };
                    out.push(format!("{}: {combos}, {notes}", g.name));
                }
            } else if *key == HISTORY_KEY {
                let n = load_history(Some(raw)).len();
                out.push(format!("Histórico de treino: {n} {}", if n == 1 { "combo" } else { "combos" }));
            } else if *key == DIARY_KEY {
                let n = load_diary(Some(raw)).notes().len();
                out.push(format!("Diário: {n} {}", if n == 1 { "luta" } else { "lutas" }));
            } else if *key == SHEETS_KEY {
                let n = Sheets::load(Some(raw)).len();
                out.push(format!("Matchups: {n} {}", if n == 1 { "ficha" } else { "fichas" }));
            } else if *key == OWN_KEY {
                let n = OwnCombos::load(Some(raw)).len();
                out.push(format!("Seus combos: {n} {}", if n == 1 { "rota" } else { "rotas" }));
            } else if *key == DEADZONE_KEY {
                out.push(format!("Zona morta da alavanca: {}", percent(load_deadzone(Some(raw)))));
            } else if let Some(g) = GAMES.iter().find(|g| Layout::of(g.id).bindings_key() == *key) {
                out.push(format!("Calibração de teclas e botões: {}", g.name));
            } else if *key == HUD_KEY {
                out.push("Preferências da janela compacta".to_owned());
            } else if let Some(g) = GAMES.iter().find(|g| Layout::of(g.id).socd_key() == *key) {
                out.push(format!("Regra de Cima e baixo juntos: {}", g.name));
            }
        }
        out
    }
}

/// Lê um arquivo de backup. Só aceita chaves conhecidas, e cada valor no formato que o app grava.
pub fn read_backup(text: &str) -> Result<Backup, String> {
    let not_ours = || "Esse arquivo não é um backup do Hit Confirm.".to_owned();
    let v: Value = serde_json::from_str(text).map_err(|_| not_ours())?;
    if v.get("app").and_then(Value::as_str) != Some(BACKUP_APP) {
        return Err(not_ours());
    }
    match v.get("version").and_then(Value::as_u64) {
        Some(n) if n <= BACKUP_VERSION => {}
        _ => return Err("Esse backup é de uma versão mais nova do Hit Confirm. Atualize o app e tente de novo.".into()),
    }
    let data = v.get("data").and_then(Value::as_object).ok_or_else(not_ours)?;
    let mut entries = Vec::new();
    for key in backup_keys() {
        let Some(value) = data.get(key) else { continue };
        let raw = match value {
            Value::String(s) => s.clone(),
            Value::Object(_) => value.to_string(),
            _ => return Err(format!("O backup está estragado ({key}).")),
        };
        let ok = if key == GAME_KEY {
            load_game(Some(&raw)).is_some()
        } else if GAMES.iter().any(|g| Layout::of(g.id).socd_key() == key) {
            // gravada como texto, sem JSON
            SocdMode::load(Some(&raw)).id() == raw
        } else {
            serde_json::from_str::<Value>(&raw).is_ok_and(|x| x.is_object())
        };
        if !ok {
            return Err(format!("O backup está estragado ({key})."));
        }
        entries.push((key, raw));
    }
    if entries.is_empty() {
        return Err("O backup está vazio.".into());
    }
    Ok(Backup { exported_at: v.get("exportedAt").and_then(Value::as_str).map(str::to_owned), entries })
}
