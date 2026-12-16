//! Importa uma vez o que a versão em Electron salvou (progresso e calibração).
//!
//! O Electron guardava o localStorage em `<config>/SF6 Guia/Local Storage/leveldb`; o WebView do app
//! novo usa outra pasta. O banco é copiado para uma pasta temporária e lido de lá: o original nunca é
//! aberto para escrita (abrir um LevelDB pode reescrever o log).

use std::path::{Path, PathBuf};

use rusty_leveldb::{DB, LdbIterator, Options};
use sf6_core::legacy::{LegacyStorage, from_entries};

/// Onde o Electron guardava o localStorage, a partir da pasta de configuração do sistema
/// (`%APPDATA%` no Windows, `~/.config` no Linux).
pub fn electron_dir(config_dir: &Path) -> PathBuf {
    config_dir.join("SF6 Guia").join("Local Storage").join("leveldb")
}

fn copy_db(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        // a trava é do app antigo; a cópia ganha a dela
        if name == "LOCK" || !entry.file_type()?.is_file() {
            continue;
        }
        std::fs::copy(entry.path(), to.join(name))?;
    }
    Ok(())
}

fn read_copy(dir: &Path) -> Option<LegacyStorage> {
    let opts = Options { create_if_missing: false, ..Options::default() };
    let mut db = DB::open(dir, opts).ok()?;
    let mut it = db.new_iter().ok()?;
    let mut entries = Vec::new();
    while let Some(kv) = it.next() {
        entries.push(kv);
    }
    drop(it);
    let _ = db.close();
    Some(from_entries(entries))
}

/// Lê o banco antigo em `dir`; sem banco, ou ilegível, não há nada para importar.
pub fn read(dir: &Path) -> LegacyStorage {
    if !dir.join("CURRENT").is_file() {
        return LegacyStorage::default();
    }
    let tmp =
        std::env::temp_dir().join(format!("sf6guia-importa-{}-{:?}", std::process::id(), std::thread::current().id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let got = copy_db(dir, &tmp).ok().and_then(|()| read_copy(&tmp)).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&tmp);
    got
}
