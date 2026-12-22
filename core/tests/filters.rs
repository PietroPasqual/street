use std::collections::HashSet;

use sf6_core::data::{Combo, ComboWithCharacter, Resource, Situation};
use sf6_core::filters::{
    ComboFilter, by_difficulty, featured_for, filter_combos, ladder, ladder_neighbors, mains_first,
};

fn c(id: &str, character: &str, difficulty: u8, resource: Resource) -> ComboWithCharacter {
    ComboWithCharacter {
        character_id: character.into(),
        combo: Combo {
            id: id.into(),
            name: id.into(),
            input: "5LP".into(),
            modern_input: None,
            modern_missing: vec![],
            difficulty,
            resource,
            damage: None,
            modern_damage: None,
            position: None,
            tip: "x".into(),
            review: None,
            situation: None,
            when: None,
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

#[test]
fn filtra_por_situacao() {
    let mut l = list();
    l[0].combo.situation = Some(Situation::Punicao);
    l[1].combo.situation = Some(Situation::Canto);
    let f = ComboFilter { situation: Some(Situation::Canto), ..Default::default() };
    let ids: Vec<&str> = filter_combos(&l, &f, &HashSet::new()).iter().map(|c| c.combo.id.as_str()).collect();
    assert_eq!(ids, ["b"]);
}

#[test]
fn combos_do_lutador_em_ordem_de_dificuldade() {
    let l: Vec<Combo> = [("w", 2), ("x", 1), ("y", 3), ("z", 1)]
        .iter()
        .map(|&(id, d)| c(id, "ryu", d, Resource::Nenhum).combo)
        .collect();
    let ids: Vec<&str> = by_difficulty(&l).iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["x", "z", "w", "y"]);
}

#[test]
fn vizinhos_seguem_a_escada_e_param_nas_pontas() {
    // fora de ordem de propósito: a escada é por dificuldade, empate mantém a ordem original
    let combos: Vec<Combo> = [
        c("dificil", "ryu", 3, Resource::Nenhum),
        c("facil", "ryu", 1, Resource::Nenhum),
        c("medio", "ryu", 2, Resource::Nenhum),
        c("facil2", "ryu", 1, Resource::Nenhum),
    ]
    .into_iter()
    .map(|x| x.combo)
    .collect();
    let id = |x: Option<&Combo>| x.map(|c| c.id.clone());
    let combos = ladder(&combos, None);
    let (antes, depois) = ladder_neighbors(&combos, "facil");
    assert_eq!((id(antes), id(depois)), (None, Some("facil2".into())));
    let (antes, depois) = ladder_neighbors(&combos, "medio");
    assert_eq!((id(antes), id(depois)), (Some("facil2".into()), Some("dificil".into())));
    let (antes, depois) = ladder_neighbors(&combos, "dificil");
    assert_eq!((id(antes), id(depois)), (Some("medio".into()), None));
    let (antes, depois) = ladder_neighbors(&combos, "nao-existe");
    assert_eq!((id(antes), id(depois)), (None, None));
}

#[test]
fn a_escada_de_uma_situacao_so_tem_combos_dela() {
    let mut l: Vec<Combo> = [("w", 2), ("x", 1), ("y", 3), ("z", 1)]
        .iter()
        .map(|&(id, d)| c(id, "ryu", d, Resource::Nenhum).combo)
        .collect();
    l[0].situation = Some(Situation::Canto);
    l[3].situation = Some(Situation::Canto);
    let canto = ladder(&l, Some(Situation::Canto));
    assert_eq!(canto.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["z", "w"]);
    assert_eq!(ladder_neighbors(&canto, "z").1.map(|c| c.id.as_str()), Some("w"));
    assert!(ladder(&l, Some(Situation::Pulo)).is_empty());
}

#[test]
fn mains_vem_na_frente_na_ordem_em_que_foram_marcados() {
    let roster = sf6_core::data::content_for("sf6").characters();
    let favorites = vec!["ken".to_string(), "ryu".to_string()];
    let list = mains_first(roster, &favorites);
    assert_eq!(list[0].id, "ken");
    assert_eq!(list[1].id, "ryu");
    assert_eq!(list.len(), roster.len());
    // o resto mantém a ordem do elenco
    let rest: Vec<&str> = list[2..].iter().map(|c| c.id.as_str()).collect();
    let original: Vec<&str> = roster.iter().map(|c| c.id.as_str()).filter(|id| *id != "ken" && *id != "ryu").collect();
    assert_eq!(rest, original);
}
