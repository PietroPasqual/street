use sf6_core::games::{GAME_KEY, GAMES, load_game};

#[test]
fn chave_do_jogo() {
    assert_eq!(GAME_KEY, "hitconfirm:jogo");
}

#[test]
fn sf6_e_o_unico_disponivel() {
    assert_eq!(GAMES.iter().map(|g| g.id).collect::<Vec<_>>(), ["sf6", "tekken8", "ggst"]);
    assert_eq!(GAMES.iter().filter(|g| g.available).map(|g| g.id).collect::<Vec<_>>(), ["sf6"]);
    assert_eq!(GAMES[0].name, "Street Fighter 6");
    assert_eq!(GAMES[1].name, "Tekken 8");
    assert_eq!(GAMES[2].name, "Guilty Gear -Strive-");
}

#[test]
fn le_o_jogo_salvo() {
    assert_eq!(load_game(Some("sf6")).map(|g| g.id), Some("sf6"));
    assert_eq!(load_game(Some("  sf6\n")).map(|g| g.id), Some("sf6"));
}

#[test]
fn jogo_em_breve_ou_desconhecido_vira_sem_escolha() {
    for raw in [None, Some(""), Some("tekken8"), Some("ggst"), Some("mk1"), Some("{}")] {
        assert!(load_game(raw).is_none(), "{raw:?}");
    }
}
