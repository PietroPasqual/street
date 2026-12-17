use std::collections::HashSet;

use sf6_core::data::{Combo, ComboWithCharacter, Resource};
use sf6_core::filters::{ComboFilter, featured_for, filter_combos};

fn c(id: &str, character: &str, difficulty: u8, resource: Resource) -> ComboWithCharacter {
    ComboWithCharacter {
        character_id: character.into(),
        combo: Combo {
            id: id.into(),
            name: id.into(),
            input: "5LP".into(),
            difficulty,
            resource,
            damage: None,
            position: None,
            tip: "x".into(),
            review: None,
        },
    }
}

fn list() -> Vec<ComboWithCharacter> {
    vec![
        c("a", "ryu", 1, Resource::Nenhum),
        c("b", "ryu", 2, Resource::Drive),
        c("d", "ken", 1, Resource::Super),
        c("e", "ken", 3, Resource::Nenhum),
    ]
}

fn ids(v: Vec<&ComboWithCharacter>) -> Vec<String> {
    v.into_iter().map(|x| x.combo.id.clone()).collect()
}

#[test]
fn sem_filtro_devolve_tudo() {
    assert_eq!(ids(filter_combos(&list(), &ComboFilter::default(), &HashSet::new())), ["a", "b", "d", "e"]);
}

#[test]
fn filtra_por_personagem() {
    let f = ComboFilter { character_id: Some("ken".into()), ..Default::default() };
    assert_eq!(ids(filter_combos(&list(), &f, &HashSet::new())), ["d", "e"]);
}

#[test]
fn combina_personagem_dificuldade_e_recurso() {
    let f = ComboFilter {
        character_id: Some("ryu".into()),
        difficulty: Some(2),
        resource: Some(Resource::Drive),
        ..Default::default()
    };
    assert_eq!(ids(filter_combos(&list(), &f, &HashSet::new())), ["b"]);
}

#[test]
fn only_pending_esconde_os_combos_aprendidos() {
    let learned: HashSet<String> = ["a".to_string(), "d".to_string()].into();
    let f = ComboFilter { only_pending: true, ..Default::default() };
    assert_eq!(ids(filter_combos(&list(), &f, &learned)), ["b", "e"]);
}

#[test]
fn devolve_lista_vazia_quando_nada_combina() {
    let f = ComboFilter { character_id: Some("ryu".into()), resource: Some(Resource::Super), ..Default::default() };
    assert!(filter_combos(&list(), &f, &HashSet::new()).is_empty());
}

#[test]
fn lutadores_para_cada_dificuldade() {
    let ids = |d| featured_for(d, 4).iter().map(|c| c.id.as_str()).collect::<Vec<_>>();
    assert_eq!(ids(1), ["ryu", "luke", "marisa", "cammy"]);
    for d in 1..=3 {
        let l = featured_for(d, 4);
        assert_eq!(l.len(), 4);
        assert!(l.iter().all(|c| !c.combos.is_empty()));
        assert!(l.iter().any(|c| c.difficulty == d), "dificuldade {d}");
    }
}

#[test]
fn destaques_vem_do_jogo_escolhido() {
    let ggst = sf6_core::data::content_for("ggst");
    let l = sf6_core::filters::featured_in(ggst, 1, 4);
    assert!(!l.is_empty());
    assert!(l.iter().all(|c| ggst.get_character(&c.id).is_some() && !c.combos.is_empty()));
    assert!(l.iter().all(|c| sf6_core::data::get_character(&c.id).is_none()));
}
