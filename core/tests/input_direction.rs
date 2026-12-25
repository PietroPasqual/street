use std::collections::HashSet;

use sf6_core::input::direction::{SocdMode, numpad, numpad_with_socd};
use sf6_core::input::recorder::Recorder;
use sf6_core::input::types::{Button, Control, Dir, Entry, InputEvent};

fn held(d: &[Dir]) -> HashSet<Dir> {
    d.iter().copied().collect()
}

#[test]
fn converte_direcoes_seguradas_olhando_para_a_direita() {
    assert_eq!(numpad(&held(&[]), true), 5);
    assert_eq!(numpad(&held(&[Dir::Down, Dir::Right]), true), 3);
    assert_eq!(numpad(&held(&[Dir::Left]), true), 4);
    assert_eq!(numpad(&held(&[Dir::Up, Dir::Right]), true), 9);
}

#[test]
fn inverte_frente_e_tras_do_lado_direito_da_tela() {
    assert_eq!(numpad(&held(&[Dir::Left]), false), 6);
    assert_eq!(numpad(&held(&[Dir::Down, Dir::Left]), false), 3);
    assert_eq!(numpad(&held(&[Dir::Right]), false), 4);
}

#[test]
fn resolve_direcoes_opostas_no_padrao_de_torneio() {
    assert_eq!(numpad(&held(&[Dir::Left, Dir::Right]), true), 5);
    assert_eq!(numpad(&held(&[Dir::Up, Dir::Down]), true), 5);
    assert_eq!(numpad(&held(&[Dir::Left, Dir::Right, Dir::Down]), true), 2);
}

fn ev(t: f64, control: Control, down: bool) -> InputEvent {
    InputEvent { t, control, down }
}
fn e(t: f64, dir: u8, press: &[Button]) -> Entry {
    Entry { t, dir, press: press.to_vec(), ..Entry::default() }
}

#[test]
fn grava_a_meia_lua_e_o_botao() {
    let mut r = Recorder::new(true);
    for x in [
        ev(0.0, Control::Down, true),
        ev(20.0, Control::Right, true),
        ev(40.0, Control::Down, false),
        ev(60.0, Control::HP, true),
    ] {
        r.feed(&x);
    }
    assert_eq!(r.entries(), [e(0.0, 2, &[]), e(20.0, 3, &[]), e(40.0, 6, &[]), e(60.0, 6, &[Button::HP])]);
}

#[test]
fn agrupa_botoes_apertados_quase_juntos() {
    let mut r = Recorder::new(true);
    r.feed(&ev(0.0, Control::LP, true));
    r.feed(&ev(30.0, Control::LK, true));
    assert_eq!(r.entries(), [e(0.0, 5, &[Button::LP, Button::LK])]);
}

#[test]
fn separa_botoes_apertados_com_intervalo() {
    let mut r = Recorder::new(true);
    for x in [ev(0.0, Control::LP, true), ev(120.0, Control::LP, false), ev(200.0, Control::LP, true)] {
        r.feed(&x);
    }
    let press: Vec<Vec<Button>> = r.entries().iter().map(|x| x.press.clone()).collect();
    assert_eq!(press, [vec![Button::LP], vec![Button::LP]]);
}

#[test]
fn respeita_o_lado_da_tela() {
    let mut r = Recorder::new(false);
    r.feed(&ev(0.0, Control::Left, true));
    assert_eq!(r.entries()[0].dir, 6);
}

#[test]
fn ignora_soltar_botao_e_controles_de_atalho() {
    let mut r = Recorder::new(true);
    for x in [ev(0.0, Control::Side, true), ev(5.0, Control::Pause, true), ev(10.0, Control::HP, false)] {
        r.feed(&x);
    }
    assert!(r.entries().is_empty());
}

#[test]
fn reset_limpa_o_historico_mas_mantem_o_que_esta_segurado() {
    let mut r = Recorder::new(true);
    r.feed(&ev(0.0, Control::Down, true));
    r.reset();
    r.feed(&ev(50.0, Control::MK, true));
    assert_eq!(r.entries(), [e(50.0, 2, &[Button::MK])]);
}

#[test]
fn guarda_no_maximo_300_momentos() {
    let mut r = Recorder::new(true);
    for i in 0..400 {
        r.feed(&ev(i as f64 * 100.0, Control::LP, true));
    }
    assert_eq!(r.entries().len(), 300);
    assert_eq!(r.entries()[0].t, 10000.0);
}

#[test]
fn socd_neutro_sf6_cpt_resolve_cima_e_baixo_para_neutro() {
    let held: HashSet<Dir> = [Dir::Up, Dir::Down].into_iter().collect();
    assert_eq!(numpad_with_socd(&held, true, SocdMode::Neutral), 5);
    assert_eq!(numpad_with_socd(&held, true, SocdMode::UpPriority), 8);
    let mut r = Recorder::new(true);
    r.set_socd(SocdMode::Neutral);
    r.feed(&ev(0.0, Control::Down, true));
    r.feed(&ev(10.0, Control::Up, true));
    assert_eq!(r.entries().last().map(|x| x.dir), Some(5));
}

#[test]
fn a_regra_de_direcoes_opostas_salva_e_volta() {
    for m in [SocdMode::Neutral, SocdMode::UpPriority] {
        assert_eq!(SocdMode::load(Some(m.id())), m);
    }
    assert_eq!(SocdMode::load(None), SocdMode::Neutral);
    assert_eq!(SocdMode::load(Some("lixo")), SocdMode::Neutral);
}
