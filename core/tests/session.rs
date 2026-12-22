use sf6_core::input::combo::parse_combo;
use sf6_core::input::judge::Attempt;
use sf6_core::session::{Bottleneck, MIN_SAMPLE, Session, Side, Tally};

fn hit() -> Attempt {
    Attempt { success: true, ..Attempt::default() }
}
fn miss(step: usize) -> Attempt {
    Attempt { failed_step: Some(step), ..Attempt::default() }
}
fn tally(hits: u32, attempts: u32) -> Tally {
    Tally { attempts, hits }
}

#[test]
fn sem_tentativa_nao_ha_taxa_nem_gargalo() {
    let s = Session::new(&parse_combo("2MK > 236P"));
    assert_eq!(s.total(), tally(0, 0));
    assert_eq!(s.side(Side::P1).tally.rate(), None);
    assert_eq!(s.bottleneck(), None);
    assert_eq!(s.missing(), MIN_SAMPLE);
}

#[test]
fn a_quebra_conta_acerto_antes_erro_nela_e_nada_depois() {
    let mut s = Session::new(&parse_combo("5LP, 5MP, 5HP > 236P"));
    s.record(Side::P1, &miss(2));
    assert_eq!([0, 1, 2, 3].map(|i| s.step(i, Side::P1)), [tally(1, 1), tally(1, 1), tally(0, 1), tally(0, 0)]);
    assert_eq!(s.step(0, Side::P2), tally(0, 0));
    s.record(Side::P1, &hit());
    assert_eq!(s.step(3, Side::P1), tally(1, 1));
    assert_eq!(s.step(2, Side::P1).rate(), Some(50));
    assert_eq!(s.side(Side::P1).tally, tally(1, 2));
}

#[test]
fn passo_nao_conferido_fica_de_fora_da_conta() {
    let mut s = Session::new(&parse_combo("5MP > HJC 5HP"));
    s.record(Side::P1, &hit());
    assert_eq!([0, 1, 2].map(|i| s.step(i, Side::P1)), [tally(1, 1), tally(0, 0), tally(1, 1)]);
}

#[test]
fn a_maior_sequencia_e_de_cada_lado() {
    let mut s = Session::new(&parse_combo("2MK > 236P"));
    for a in [hit(), hit(), miss(1), hit()] {
        s.record(Side::P1, &a);
    }
    s.record(Side::P2, &hit());
    assert_eq!(s.total(), tally(4, 5));
    assert_eq!((s.side(Side::P1).best, s.side(Side::P2).best), (2, 1));
    assert_eq!(s.side(Side::P1).tally.rate(), Some(75));
}

#[test]
fn o_gargalo_e_o_passo_com_a_menor_taxa_e_diz_o_lado() {
    let mut s = Session::new(&parse_combo("5LP, 5MP, 5HP > 236P"));
    for a in [hit(), hit(), hit(), miss(1)] {
        s.record(Side::P1, &a);
    }
    for a in [miss(3), miss(3), hit()] {
        s.record(Side::P2, &a);
    }
    assert_eq!(s.bottleneck(), Some(Bottleneck { step: 3, side: Some(Side::P2), rate: 33 }));
}

#[test]
fn poucas_tentativas_ou_nenhum_erro_nao_apontam_gargalo() {
    let mut s = Session::new(&parse_combo("2MK > 236P"));
    s.record(Side::P1, &miss(1));
    s.record(Side::P1, &miss(1));
    assert_eq!((s.bottleneck(), s.missing()), (None, 1));
    s.record(Side::P1, &miss(1));
    assert_eq!(s.bottleneck(), Some(Bottleneck { step: 1, side: Some(Side::P1), rate: 0 }));

    let mut perfeito = Session::new(&parse_combo("2MK > 236P"));
    for _ in 0..5 {
        perfeito.record(Side::P2, &hit());
    }
    assert_eq!((perfeito.bottleneck(), perfeito.missing()), (None, 0));
}

#[test]
fn empate_fica_com_o_passo_que_vem_antes() {
    let mut s = Session::new(&parse_combo("5LP, 5MP"));
    for a in [miss(0), miss(0), miss(1), miss(1), hit(), hit()] {
        s.record(Side::P1, &a);
    }
    // 4 de 6 no primeiro e 2 de 4 no segundo
    assert_eq!(s.bottleneck().map(|b| (b.step, b.rate)), Some((1, 50)));
    s.record(Side::P1, &miss(0));
    s.record(Side::P1, &miss(0));
    assert_eq!(s.bottleneck().map(|b| (b.step, b.rate)), Some((0, 50)));
}

#[test]
fn taxa_arredonda_para_baixo_para_100_ser_so_sem_erro() {
    assert_eq!(tally(199, 200).rate(), Some(99));
    assert_eq!(tally(200, 200).rate(), Some(100));
    assert_eq!(tally(2, 3).rate(), Some(66));
}

#[test]
fn tentativa_sem_lado_entra_no_total_e_no_gargalo() {
    let mut s = Session::new(&parse_combo("5LP, 5MP"));
    for a in [hit(), miss(1), miss(1), miss(1)] {
        s.record(None, &a);
    }
    assert_eq!((s.total(), s.unsided()), (tally(1, 4), tally(1, 4)));
    assert_eq!(s.side(Side::P1).tally, tally(0, 0));
    assert_eq!(s.bottleneck(), Some(Bottleneck { step: 1, side: None, rate: 25 }));
    assert_eq!(s.missing(), 0);
}
