//! Arquivos do app desktop (backup e combos): grava direto na pasta Downloads (o download do WebView varia de
//! sistema para sistema) e diz à interface onde ficou.

use std::path::{Path, PathBuf};

/// Nome do arquivo para a data `AAAA-MM-DD`; com um igual na pasta, ganha " (2)", " (3)"...
/// Uma data fora do formato vira só "hit-confirm-backup.json" (o nome nunca sai da pasta).
pub fn backup_path(dir: &Path, date: &str, exists: impl Fn(&Path) -> bool) -> PathBuf {
    let ok = date.len() == 10 && date.chars().all(|c| c.is_ascii_digit() || c == '-');
    let stem = if ok { format!("hit-confirm-backup-{date}") } else { "hit-confirm-backup".to_owned() };
    free_path(dir, &stem, exists)
}

/// O arquivo de combos de um lutador; um id fora do formato vira só "hit-confirm-combos.json".
pub fn combos_path(dir: &Path, fighter: &str, exists: impl Fn(&Path) -> bool) -> PathBuf {
    let letters = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    let ok = (1..=40).contains(&fighter.len()) && fighter.chars().all(letters);
    let stem = if ok { format!("hit-confirm-combos-{fighter}") } else { "hit-confirm-combos".to_owned() };
    free_path(dir, &stem, exists)
}

fn free_path(dir: &Path, stem: &str, exists: impl Fn(&Path) -> bool) -> PathBuf {
    let first = dir.join(format!("{stem}.json"));
    if !exists(&first) {
        return first;
    }
    (2..).map(|n| dir.join(format!("{stem} ({n}).json"))).find(|p| !exists(p)).expect("algum nome livre")
}

/// Grava `contents` em `dir` e devolve o caminho completo.
pub fn save(dir: &Path, date: &str, contents: &str) -> Result<PathBuf, String> {
    write(dir, backup_path(dir, date, |p| p.exists()), contents)
}

pub fn save_combos(dir: &Path, fighter: &str, contents: &str) -> Result<PathBuf, String> {
    write(dir, combos_path(dir, fighter, |p| p.exists()), contents)
}

fn write(dir: &Path, path: PathBuf, contents: &str) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    std::fs::write(&path, contents).map_err(|e| e.to_string())?;
    Ok(path)
}
