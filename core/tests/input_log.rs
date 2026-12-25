use sf6_core::input::log::{TRAIL_MAX, direction_trail, frames};
use sf6_core::input::types::{Button, Entry};

fn d(t: f64, dir: u8) -> Entry {
    Entry { t, dir, press: vec![], ..Entry::default() }
}
fn p(t: f64, dir: u8) -> Entry {
    Entry { t, dir, press: vec![Button::HP], ..Entry::default() }
}

#[test]
fn milissegundos_viram_frames_de_60_fps() {
    assert_eq!(frames(0.0), 0);
    assert_eq!(frames(16.7), 1);
    assert_eq!(frames(183.0), 11);
    assert_eq!(frames(1000.0), 60);
}

#[test]
fn rastro_do_hadoken_mostra_o_caminho_sem_a_direcao_do_aperto() {
    let e = [d(0.0, 2), d(40.0, 3), d(80.0, 6), p(100.0, 6)];
    assert_eq!(direction_trail(&e, 3), [2, 3]);
}

#[test]
fn sem_a_diagonal_o_rastro_deixa_o_buraco_a_vista() {
    let e = [d(0.0, 2), d(60.0, 6), p(90.0, 6)];
    assert_eq!(direction_trail(&e, 2), [2]);
}

#[test]
fn rastro_para_no_aperto_anterior_e_na_janela() {
    // o 4 veio antes do aperto anterior; o 1 ficou longe demais no tempo
    let e = [d(0.0, 4), p(10.0, 4), d(20.0, 1), d(700.0, 2), d(740.0, 3), p(760.0, 3)];
    assert_eq!(direction_trail(&e, 5), [2]);
    assert!(direction_trail(&e, 1).is_empty());
}

#[test]
fn rastro_sem_repeticao_e_com_tamanho_maximo() {
    let mut e: Vec<Entry> = (0..20).map(|i| d(f64::from(i) * 10.0, if i % 2 == 0 { 4 } else { 6 })).collect();
    e.insert(1, d(5.0, 4));
    e.push(p(210.0, 5));
    let trail = direction_trail(&e, e.len() - 1);
    assert_eq!(trail.len(), TRAIL_MAX);
    assert!(trail.windows(2).all(|w| w[0] != w[1]));
    assert!(direction_trail(&e, 99).is_empty());
}
