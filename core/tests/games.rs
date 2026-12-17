use sf6_core::data::{Resource, Situation};
use sf6_core::games::{GAME_KEY, GAMES, load_game};

#[test]
fn chave_do_jogo() {
    assert_eq!(GAME_KEY, "hitconfirm:jogo");
}

#[test]
fn os_tres_jogos_disponiveis() {
    assert_eq!(GAMES.iter().map(|g| g.id).collect::<Vec<_>>(), ["sf6", "tekken8", "ggst"]);
    assert!(GAMES.iter().all(|g| g.available));
    assert_eq!(GAMES[0].name, "Street Fighter 6");
    assert_eq!(GAMES[1].name, "Tekken 8");
    assert_eq!(GAMES[2].name, "Guilty Gear -Strive-");
}

#[test]
fn le_o_jogo_salvo() {
    assert_eq!(load_game(Some("sf6")).map(|g| g.id), Some("sf6"));
    assert_eq!(load_game(Some("  sf6\n")).map(|g| g.id), Some("sf6"));
    assert_eq!(load_game(Some("ggst")).map(|g| g.id), Some("ggst"));
    assert_eq!(load_game(Some("tekken8")).map(|g| g.id), Some("tekken8"));
}

#[test]
fn jogo_desconhecido_vira_sem_escolha() {
    for raw in [None, Some(""), Some("tekken7"), Some("mk1"), Some("{}")] {
        assert!(load_game(raw).is_none(), "{raw:?}");
    }
}

#[test]
fn textos_por_jogo() {
    assert_eq!(GAMES[0].progress_key, "sf6guia:progress");
    assert_eq!(GAMES[2].progress_key, "hitconfirm:progress:ggst");
    assert_eq!((GAMES[0].supers_title, GAMES[2].supers_title), ("Super Arts", "Overdrives"));
    assert_eq!((GAMES[0].cover, GAMES[2].cover), ("ryu", "sol"));
    assert!(GAMES[0].reads_inputs && !GAMES[2].reads_inputs);
    assert_eq!(GAMES[2].resources, [Resource::Nenhum, Resource::Tension]);
    assert_eq!(GAMES[0].resources, [Resource::Nenhum, Resource::Drive, Resource::Super]);
    assert!(GAMES[2].reference.starts_with("Guilty Gear -Strive-"));
    // cada lutador tem a própria versão conferida; o rodapé não promete uma só
    assert!(GAMES[2].reference.contains("Dustloop"));
    assert_eq!((GAMES[0].supers_note, GAMES[2].supers_note), ("Gastam a barra de Super", "Gastam metade da Tensão"));
}

#[test]
fn tekken_tem_heat_parede_e_notacao_propria() {
    let t = &GAMES[1];
    assert_eq!(t.progress_key, "hitconfirm:progress:tekken8");
    assert_eq!(t.resources, [Resource::Nenhum, Resource::Heat]);
    assert!(t.situations.contains(&Situation::Parede));
    assert!(!t.situations.contains(&Situation::Canto) && !t.situations.contains(&Situation::Pulo));
    assert_eq!(t.notation.style, sf6_core::notation::Style::Tekken);
    assert!(t.reference.contains("Wavu"));
    assert!(!t.reads_inputs);
    // SF6 e Strive continuam com as seis situações de antes
    assert_eq!(GAMES[0].situations.len(), 6);
    assert_eq!(GAMES[2].situations, GAMES[0].situations);
}
