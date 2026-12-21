// Retrato e rosto de cada lutador, em ui/art (copiados para o app pelo Trunk).
use std::collections::BTreeSet;
use std::path::PathBuf;

use sf6_core::data::content_for;

const GAMES: [&str; 3] = ["sf6", "ggst", "tekken8"];

fn art(kind: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ui/art").join(kind)
}

fn files(kind: &str) -> BTreeSet<String> {
    std::fs::read_dir(art(kind))
        .unwrap_or_else(|e| panic!("ui/art/{kind}: {e}"))
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect()
}

#[test]
fn todo_lutador_tem_retrato_e_rosto() {
    for (game, kind) in GAMES.iter().flat_map(|g| ["portraits", "icons"].map(|k| (*g, k))) {
        let kind = &format!("{game}/{kind}");
        let have = files(kind);
        let want: BTreeSet<String> = content_for(game).characters().iter().map(|c| format!("{}.webp", c.id)).collect();
        let missing: Vec<_> = want.difference(&have).collect();
        let extra: Vec<_> = have.difference(&want).collect();
        assert!(missing.is_empty(), "{kind} faltando: {missing:?}");
        assert!(extra.is_empty(), "{kind} sem lutador: {extra:?}");
    }
}

#[test]
fn imagens_sao_webp_e_leves() {
    // o instalador leva todas: cada retrato fica abaixo de 160 KB e cada rosto abaixo de 16 KB
    for (kind, max) in
        GAMES.iter().flat_map(|g| [(format!("{g}/portraits"), 160 * 1024), (format!("{g}/icons"), 16 * 1024)])
    {
        let kind = kind.as_str();
        for name in files(kind) {
            let bytes = std::fs::read(art(kind).join(&name)).unwrap();
            assert!(bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP", "{kind}/{name} não é WebP");
            assert!(bytes.len() <= max, "{kind}/{name}: {} bytes", bytes.len());
        }
    }
}
