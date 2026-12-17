//! Backup no app desktop: grava o arquivo direto na pasta Downloads (o download do WebView varia de sistema
//! para sistema) e diz à interface onde ele ficou.

use std::path::{Path, PathBuf};

/// Nome do arquivo para a data `AAAA-MM-DD`; com um igual na pasta, ganha " (2)", " (3)"...
/// Uma data fora do formato vira só "hit-confirm-backup.json" (o nome nunca sai da pasta).
pub fn backup_path(dir: &Path, date: &str, exists: impl Fn(&Path) -> bool) -> PathBuf {
    let ok = date.len() == 10 && date.chars().all(|c| c.is_ascii_digit() || c == '-');
    let stem = if ok { format!("hit-confirm-backup-{date}") } else { "hit-confirm-backup".to_owned() };
    let first = dir.join(format!("{stem}.json"));
    if !exists(&first) {
        return first;
    }
    (2..).map(|n| dir.join(format!("{stem} ({n}).json"))).find(|p| !exists(p)).expect("algum nome livre")
}

/// Grava `contents` em `dir` e devolve o caminho completo.
pub fn save(dir: &Path, date: &str, contents: &str) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let path = backup_path(dir, date, |p| p.exists());
    std::fs::write(&path, contents).map_err(|e| e.to_string())?;
    Ok(path)
}
