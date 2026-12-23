//! Movimento de Super e de golpe no ar: o que o jogo aceita passa, e o que solta outro golpe não.
use sf6_core::data::{Character, characters};
use sf6_core::input::combo::{Step, parse_combo, parse_combo_for};
use sf6_core::input::judge::{Break, Verdict, judge};
use sf6_core::input::log::FRAME_MS;
use sf6_core::input::types::{Button, Entry};

use Button::*;

fn d(f: f64, dir: u8) -> Entry {
    Entry { t: f * FRAME_MS, dir, press: vec![], ..Entry::default() }
}
fn p(f: f64, dir: u8, press: &[Button]) -> Entry {
    Entry { t: f * FRAME_MS, dir, press: press.to_vec(), ..Entry::default() }
}
fn at(f: f64) -> Option<f64> {
    Some(f * FRAME_MS)
}
fn who(id: &str) -> &'static Character {
    characters().iter().find(|c| c.id == id).expect("lutador")
}
fn combo(id: &str, input: &str) -> Vec<Step> {
    parse_combo_for(who(id), input)
}
fn why(v: &Verdict) -> &str {
    v.steps.iter().find_map(|s| s.reason.as_deref()).unwrap_or("")
}
/// 5HP e, dois frames por direção a partir do 8, o movimento de `dirs` com `end` no fim.
fn after_hp(dirs: &[u8], end: &[Button]) -> Vec<Entry> {
    let mut e = vec![p(0.0, 5, &[HP])];
    let mut t = 8.0;
    for &dir in dirs {
        e.push(d(t, dir));
        t += 2.0;
    }
    e.push(p(t, *dirs.last().unwrap_or(&5), end));
    e
}

#[test]
fn uma_meia_lua_e_o_especial_e_nao_o_super() {
    let steps = combo("ryu", "5HP > SA1");
    assert!(judge(&steps, &after_hp(&[2, 3, 6, 2, 3, 6], &[LP]), None).success);
    let v = judge(&steps, &after_hp(&[2, 3, 6], &[LP]), at(200.0));
    assert_eq!(why(&v), "Faltou o SA1: faça ↓↘→↓↘→ inteiro");
    assert_eq!(v.finished[0].broke, Some(Break::Motion));
}

#[test]
fn os_atalhos_do_super_passam() {
    let steps = combo("ryu", "5HP > SA1");
    for dirs in [&[2, 3, 6, 2, 6][..], &[2, 6, 2, 3, 6], &[2, 3, 2, 3, 6], &[2, 3, 6, 3, 6], &[2, 3, 6, 5, 2, 3, 6]] {
        assert!(judge(&steps, &after_hp(dirs, &[LP]), None).success, "{dirs:?}");
    }
    // sem nenhuma diagonal não é meia-lua
    assert!(!judge(&steps, &after_hp(&[2, 6, 2, 6], &[LP]), at(200.0)).success);
    // para trás, o mesmo
    let steps = combo("ryu", "5HP > SA2");
    assert!(judge(&steps, &after_hp(&[2, 1, 4, 2, 1, 4], &[LP]), None).success);
    assert!(!judge(&steps, &after_hp(&[2, 1, 4], &[LP]), at(200.0)).success);
}

#[test]
fn a_primeira_meia_lua_do_super_pode_vir_antes_do_normal() {
    // 236 2MK 36K: o jeito comum de cancelar o normal agachado em Super
    let steps = combo("ryu", "2MK > SA3");
    let e = [d(0.0, 2), d(2.0, 3), d(4.0, 6), d(6.0, 2), p(7.0, 2, &[MK]), d(12.0, 3), d(14.0, 6), p(16.0, 6, &[HK])];
    assert!(judge(&steps, &e, None).success);
}

#[test]
fn o_super_perde_a_primeira_direcao_depois_do_tempo_do_jogo() {
    // nota oficial de 27/09/2023: 9 frames entre o ↓ e o ↘; o app dá 3 de folga
    let steps = combo("ryu", "5HP > SA1");
    let slow = |gap: f64| {
        let end = 10.0 + gap;
        [
            p(0.0, 5, &[HP]),
            d(4.0, 2),
            d(6.0, 5),
            d(6.0 + gap, 3),
            d(end - 2.0, 6),
            d(end, 2),
            d(end + 2.0, 3),
            d(end + 4.0, 6),
            p(end + 5.0, 6, &[LP]),
        ]
    };
    assert!(judge(&steps, &slow(11.0), None).success);
    assert!(!judge(&steps, &slow(14.0), at(200.0)).success);
}

#[test]
fn super_de_carga_pede_a_carga_e_o_movimento() {
    let steps = combo("guile", "5HP > SA1");
    let charged = |hold: f64, dirs: &[u8]| {
        let mut e = vec![d(0.0, 4), p(hold - 10.0, 4, &[HP])];
        let mut t = hold;
        for &dir in dirs {
            e.push(d(t, dir));
            t += 2.0;
        }
        e.push(p(t, 6, &[LP]));
        judge(&steps, &e, at(300.0))
    };
    assert!(charged(50.0, &[6, 4, 6]).success);
    assert_eq!(why(&charged(50.0, &[6])), "Faltou o SA1: faça ↓↘→↓↘→ inteiro".replace("↓↘→↓↘→", "[←]→←→"));
    assert_eq!(why(&charged(30.0, &[6, 4, 6])), "Carga curta em ←: 30 de 45 frames.");
    // a carga do especial vale para o Super: [4]6P e depois 46P
    let steps = combo("guile", "[4]6LP > SA1");
    let e = [d(0.0, 4), d(46.0, 6), p(47.0, 6, &[LP]), d(50.0, 4), d(53.0, 6), p(54.0, 6, &[HP])];
    assert!(judge(&steps, &e, None).success);
}

#[test]
fn dois_giros_pedem_mais_que_um() {
    let steps = combo("zangief", "5HP > SA3");
    assert!(judge(&steps, &after_hp(&[6, 2, 4, 8, 6, 2, 4], &[HP]), None).success);
    let v = judge(&steps, &after_hp(&[6, 2, 4, 8], &[HP]), at(200.0));
    assert_eq!(why(&v), "Faltou o SA3: faça dois giros inteiros");
}

#[test]
fn especial_no_ar_pede_o_movimento() {
    let steps = parse_combo("5HP > j.236PP");
    let e = |dirs: &[u8]| {
        let mut e = vec![p(0.0, 5, &[HP]), d(6.0, 9)];
        let mut t = 12.0;
        for &dir in dirs {
            e.push(d(t, dir));
            t += 2.0;
        }
        e.push(p(t, 6, &[LP, MP]));
        judge(&steps, &e, at(300.0))
    };
    assert!(e(&[2, 3, 6]).success);
    let v = e(&[6]);
    assert_eq!(why(&v), "Faltou ↓ no movimento ↓↘→.");
    assert_eq!(v.finished[0].broke, Some(Break::Motion));
}

#[test]
fn golpe_no_ar_com_direcao_aceita_a_diagonal() {
    let steps = parse_combo("5HP > j.4MP");
    let e = |dir| [p(0.0, 5, &[HP]), d(6.0, 9), d(12.0, dir), p(20.0, dir, &[MP])];
    for dir in [1, 4, 7] {
        assert!(judge(&steps, &e(dir), None).success, "{dir}");
    }
    assert!(!judge(&steps, &e(6), at(300.0)).success);
    // sem direção escrita, qualquer uma serve
    assert!(judge(&parse_combo("5HP > j.MP"), &e(6), None).success);
}
