//! O que a versão anterior (Electron) deixou no localStorage do Chromium.
//!
//! O WebView do app novo guarda os dados em outra pasta, então manter as mesmas chaves não basta:
//! a casca lê o banco LevelDB antigo e entrega estes valores uma vez, na primeira abertura.
//!
//! Formato do Chromium: chave `_<origem>\0` + texto; texto e valor com 1 byte de prefixo:
//! `0x01` = Latin-1, `0x00` = UTF-16LE. A página do Electron era `file://`.

use serde::Serialize;

use crate::input::bindings::BINDINGS_KEY;
use crate::progress::PROGRESS_KEY;

const ORIGIN_PREFIX: &[u8] = b"_file://\0";

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct LegacyStorage {
    pub progress: Option<String>,
    pub bindings: Option<String>,
}

fn decode_str(b: &[u8]) -> Option<String> {
    match b.split_first()? {
        (1, rest) => Some(rest.iter().map(|&c| char::from(c)).collect()),
        (0, rest) if rest.len() % 2 == 0 => {
            let units: Vec<u16> = rest.chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]])).collect();
            String::from_utf16(&units).ok()
        }
        _ => None,
    }
}

/// Uma entrada do banco: `(chave do localStorage, valor)`, só se for da página do app.
pub fn decode_entry(key: &[u8], value: &[u8]) -> Option<(String, String)> {
    let name = key.strip_prefix(ORIGIN_PREFIX)?;
    Some((decode_str(name)?, decode_str(value)?))
}

/// Junta só as chaves do app.
pub fn from_entries(entries: impl IntoIterator<Item = (Vec<u8>, Vec<u8>)>) -> LegacyStorage {
    let mut out = LegacyStorage::default();
    for (k, v) in entries {
        match decode_entry(&k, &v) {
            Some((name, value)) if name == PROGRESS_KEY => out.progress = Some(value),
            Some((name, value)) if name == BINDINGS_KEY => out.bindings = Some(value),
            _ => {}
        }
    }
    out
}
