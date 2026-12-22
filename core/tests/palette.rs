use sf6_core::palette::{score, score_with_aliases};

#[test]
fn acento_ponto_e_hifen_nao_atrapalham() {
    assert_eq!(score("aki", "A.K.I."), Some(0));
    assert_eq!(score("m bison", "M. Bison"), Some(0));
    assert_eq!(score("chunli", "Chun-Li"), Some(0));
    assert_eq!(score("punicao", "Punição com Hadoken"), Some(0));
}

#[test]
fn comeco_do_nome_vence_comeco_de_palavra_que_vence_o_meio() {
    let order = ["Bison", "M. Bison", "Ambison"].map(|t| score("bison", t));
    assert_eq!(order, [Some(0), Some(1), Some(2)]);
}

#[test]
fn todas_as_palavras_precisam_aparecer_em_qualquer_ordem() {
    assert_eq!(score("hadoken poke", "Poke com Hadoken"), Some(2));
    assert_eq!(score("hadoken soco", "Poke com Hadoken"), None);
    assert_eq!(score("", "Qualquer coisa"), Some(0));
}

#[test]
fn o_outro_nome_tambem_acha_mas_vem_depois() {
    assert_eq!(score_with_aliases("corner", "Canto", "corner parede"), Some(2));
    assert_eq!(score_with_aliases("canto", "Canto", "corner parede"), Some(0));
    assert_eq!(score_with_aliases("dr", "Drive Rush", "DR DRC"), Some(0));
    assert_eq!(score_with_aliases("xyz", "Canto", "corner"), None);
}
