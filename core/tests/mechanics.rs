use std::collections::HashSet;

use sf6_core::data::content_for;
use sf6_core::filters::{ComboFilter, filter_combos};
use sf6_core::games::GAMES;
use sf6_core::mechanics::{Mechanic, mechanics_for};

fn mechanic(game: &str, id: &str) -> &'static Mechanic {
    mechanics_for(game).iter().find(|m| m.id == id).unwrap_or_else(|| panic!("{id} em {game}"))
}

fn inputs(game: &str, id: &str) -> Vec<&'static str> {
    let m = mechanic(game, id);
    content_for(game).all_combos().iter().filter(|c| m.matches(&c.combo)).map(|c| c.combo.input.as_str()).collect()
}

#[test]
fn toda_mecanica_de_todo_jogo_acha_pelo_menos_um_combo() {
    for game in &GAMES {
        let mut ids = HashSet::new();
        for m in mechanics_for(game.id) {
            assert!(!inputs(game.id, m.id).is_empty(), "{} em {}", m.label, game.id);
            assert!(ids.insert(m.id), "{} repetida em {}", m.id, game.id);
        }
    }
}

#[test]
fn drive_rush_acha_dr_e_drc_e_so_eles() {
    let found = inputs("sf6", "drive-rush");
    let by_hand = content_for("sf6").all_combos().iter().filter(|c| c.combo.input.contains("DR")).count();
    assert_eq!(found.len(), by_hand);
    assert!(found.iter().all(|i| i.contains("DR")));
}

#[test]
fn a_palavra_vale_inteira() {
    // DI não casa com direção nem com outra sigla; T! casa colado na sequência
    assert!(
        inputs("sf6", "drive-impact").iter().all(|i| i.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w == "DI"))
    );
    assert!(inputs("tekken8", "tornado").iter().all(|i| i.contains("T!")));
    assert!(inputs("tekken8", "tornado").len() > 200);
}

#[test]
fn o_filtro_de_combos_combina_mecanica_com_o_resto() {
    let all = content_for("sf6").all_combos();
    let none = HashSet::new();
    let rush = ComboFilter { mechanic: Some(mechanic("sf6", "drive-rush")), ..Default::default() };
    let ryu = ComboFilter { character_id: Some("ryu".into()), ..rush.clone() };
    let (rush, ryu) = (filter_combos(all, &rush, &none), filter_combos(all, &ryu, &none));
    assert!(!ryu.is_empty() && ryu.len() < rush.len());
    assert!(ryu.iter().all(|c| c.character_id == "ryu" && c.combo.input.contains("DR")));
}

#[test]
fn a_barra_skybound_acha_o_que_gasta_barra_junto_com_bravura() {
    // o recurso de um combo com Raging Strike é Bravura; o filtro da barra precisa achar a Skybound Art dele também
    let found = inputs("gbvsr", "skybound");
    assert!(found.iter().any(|i| i.contains("RS") && i.contains("236236H")));
    assert!(found.iter().any(|i| i.contains("214U") && !i.contains("236236")));
    assert!(inputs("gbvsr", "raging-strike").iter().all(|i| i.contains("RS")));
}
