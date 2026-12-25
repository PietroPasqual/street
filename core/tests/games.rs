use sf6_core::data::{Resource, Situation};
use sf6_core::games::{GAME_KEY, GAMES, load_game};

#[test]
fn chave_do_jogo() {
    assert_eq!(GAME_KEY, "hitconfirm:jogo");
}

#[test]
fn os_seis_jogos_disponiveis() {
    assert_eq!(GAMES.iter().map(|g| g.id).collect::<Vec<_>>(), ["sf6", "tekken8", "ggst", "gbvsr", "2xko", "bbcf"]);
    assert!(GAMES.iter().all(|g| g.available));
    assert_eq!(GAMES[0].name, "Street Fighter 6");
    assert_eq!(GAMES[1].name, "Tekken 8");
    assert_eq!(GAMES[2].name, "Guilty Gear -Strive-");
    assert_eq!(GAMES[3].name, "Granblue Fantasy Versus: Rising");
    assert_eq!(GAMES[4].name, "2XKO");
    assert_eq!(GAMES[5].name, "BlazBlue: Central Fiction");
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
    // SF6 e Strive continuam com as seis situações de antes
    assert_eq!(GAMES[0].situations.len(), 6);
    assert_eq!(GAMES[2].situations, GAMES[0].situations);
}

#[test]
fn granblue_tem_as_duas_barras_e_so_um_controle() {
    let g = &GAMES[3];
    assert_eq!((g.id, g.short, g.cover), ("gbvsr", "GBVSR", "gran"));
    assert_eq!(g.progress_key, "hitconfirm:progress:gbvsr");
    assert_eq!(g.resources, [Resource::Nenhum, Resource::Skybound, Resource::Bravery]);
    assert_eq!(g.situations, GAMES[2].situations);
    assert_eq!(g.supers_title, "Skybound Arts");
    assert!(!g.has_modern);
    assert!(g.reference.contains("Dustloop"));
}

#[test]
fn o_2xko_conta_as_barras_gastas() {
    let g = &GAMES[4];
    assert_eq!((g.id, g.short, g.cover), ("2xko", "2XKO", "ekko"));
    assert_eq!(g.progress_key, "hitconfirm:progress:2xko");
    assert_eq!(g.resources, [Resource::Nenhum, Resource::Bar1, Resource::Bar2, Resource::Bar3]);
    assert_eq!(g.situations, GAMES[2].situations);
    assert!(!g.has_modern);
    assert!(g.reference.contains("2XKO Wiki"));
}

#[test]
fn o_blazblue_gasta_heat_ou_overdrive() {
    let g = &GAMES[5];
    assert_eq!((g.id, g.short, g.cover), ("bbcf", "BBCF", "ragna"));
    assert_eq!(g.progress_key, "hitconfirm:progress:bbcf");
    assert_eq!(g.resources, [Resource::Nenhum, Resource::Heat, Resource::Overdrive]);
    assert_eq!(g.situations, GAMES[2].situations);
    assert_eq!(g.supers_title, "Distortion Drives");
    assert!(!g.has_modern);
    assert!(g.reference.contains("Dustloop"));
}
