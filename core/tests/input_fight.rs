//! O modo Luta: o que conta como tentativa e de que lado ela saiu.
use sf6_core::input::combo::parse_combo;
use sf6_core::input::fight::{Fight, MAX_EXECUTED, judge_fight};
use sf6_core::input::judge::Break;
use sf6_core::input::log::FRAME_MS;
use sf6_core::input::types::{Button, Entry};
use sf6_core::session::Side;

use Button::*;

fn d(f: f64, dir: u8) -> Entry {
    Entry { t: f * FRAME_MS, dir, press: vec![], ..Entry::default() }
}
fn p(f: f64, dir: u8, press: &[Button]) -> Entry {
    Entry { t: f * FRAME_MS, dir, press: press.to_vec(), ..Entry::default() }
}
fn fight(input: &str, entries: &[Entry], now: f64) -> Fight {
    judge_fight(&parse_combo(input), entries, Some(now * FRAME_MS))
}
/// `2MK > 236HP` começando em `t`, olhando para a direita ou para a esquerda.
fn hadoken(t: f64, right: bool) -> Vec<Entry> {
    let (down_forward, forward) = if right { (3, 6) } else { (1, 4) };
    vec![
        d(t, 2),
        p(t + 1.0, 2, &[MK]),
        d(t + 10.0, down_forward),
        d(t + 12.0, forward),
        p(t + 14.0, forward, &[HP]),
        d(t + 18.0, 5),
    ]
}
fn results(f: &Fight) -> Vec<(bool, Option<Side>)> {
    f.attempts.iter().map(|a| (a.attempt.success, a.side)).collect()
}
fn reasons(f: &Fight) -> Vec<Option<String>> {
    f.attempts.iter().map(|a| a.reason()).collect()
}

#[test]
fn golpe_solto_nao_conta() {
    // seis rasteiras no meio de outros golpes e um combo certo: antes eram seis erros e um acerto
    let mut e = Vec::new();
    for i in 0..6 {
        let t = f64::from(i) * 100.0;
        e.extend([d(t, 2), p(t + 1.0, 2, &[MK]), d(t + 20.0, 5), p(t + 60.0, 5, &[LP])]);
    }
    e.extend(hadoken(700.0, true));
    assert_eq!(results(&fight("2MK > 236HP", &e, 900.0)), [(true, Some(Side::P1))]);
}

#[test]
fn o_lado_e_descoberto_pelo_comando() {
    let mut e = hadoken(0.0, true);
    e.extend(hadoken(200.0, false));
    let f = fight("2MK > 236HP", &e, 400.0);
    assert_eq!(results(&f), [(true, Some(Side::P1)), (true, Some(Side::P2))]);
    assert!(f.attempts.iter().all(|a| a.cause.is_none()));
}

#[test]
fn combo_igual_dos_dois_lados_conta_uma_vez_e_sem_lado() {
    let e = [p(0.0, 5, &[LP]), p(20.0, 5, &[MP]), p(45.0, 5, &[HP])];
    assert_eq!(results(&fight("5LP, 5MP, 5HP", &e, 200.0)), [(true, None)]);
}

#[test]
fn botao_certo_com_movimento_ou_tempo_errado_conta() {
    // olhando para a esquerda, faltou a diagonal
    let e = [d(0.0, 2), p(1.0, 2, &[MK]), d(12.0, 4), p(14.0, 4, &[HP])];
    let f = fight("2MK > 236HP", &e, 200.0);
    assert_eq!(results(&f), [(false, Some(Side::P2))]);
    assert_eq!(reasons(&f), [Some("Faltou ↘ no movimento ↓↘→.".to_owned())]);

    let late = [d(0.0, 2), p(1.0, 2, &[MK]), d(42.0, 3), d(44.0, 6), p(46.0, 6, &[HP])];
    let f = fight("2MK > 236HP", &late, 200.0);
    assert_eq!(
        (results(&f), reasons(&f)),
        (vec![(false, Some(Side::P1))], vec![Some("Tarde: 15f depois, não cancela".to_owned())])
    );
}

#[test]
fn combo_longo_que_para_no_meio_conta_e_o_que_nem_comecou_nao() {
    let e = [p(0.0, 5, &[LP]), p(20.0, 5, &[MP])];
    let f = fight("5LP, 5MP, 5HP", &e, 300.0);
    assert_eq!(results(&f), [(false, None)]);
    assert!(fight("5LP, 5MP, 5HP", &e[..1], 300.0).attempts.is_empty());
}

#[test]
fn enquanto_um_lado_segue_vivo_a_quebra_do_outro_espera() {
    // 2MK > 236HP > SA3 olhando para a direita: a leitura da esquerda quebra no HP
    let e = hadoken(0.0, true);
    let f = fight("2MK > 236HP, 5MP", &e, 20.0);
    assert!(f.live && f.attempts.is_empty(), "{f:?}");
    let f = fight("2MK > 236HP, 5MP", &e, 300.0);
    assert!(!f.live);
    assert_eq!(results(&f), [(false, Some(Side::P1))]);
}

#[test]
fn cada_tentativa_guarda_o_proprio_motivo_e_os_proprios_comandos() {
    // faltou a diagonal; tarde demais; e certo, do outro lado
    let mut e = vec![d(0.0, 2), p(1.0, 2, &[MK]), d(12.0, 5), d(13.0, 6), p(14.0, 6, &[HP]), d(18.0, 5)];
    e.extend([d(200.0, 2), p(201.0, 2, &[MK]), d(242.0, 3), d(244.0, 6), p(246.0, 6, &[HP]), d(250.0, 5)]);
    e.extend(hadoken(400.0, false));
    let f = fight("2MK > 236HP", &e, 600.0);
    assert_eq!(results(&f), [(false, Some(Side::P1)), (false, Some(Side::P1)), (true, Some(Side::P2))]);
    let why = reasons(&f);
    assert_eq!(why[0].as_deref(), Some("Faltou ↘ no movimento ↓↘→."));
    assert!(why[1].as_deref().is_some_and(|w| w.starts_with("Tarde:")), "{why:?}");
    assert_eq!(why[2], None);

    let dirs: Vec<Vec<u8>> = f.attempts.iter().map(|a| a.executed.iter().map(|e| e.dir).collect()).collect();
    assert_eq!(dirs[0], [2, 2, 5, 6, 6]);
    assert_eq!(dirs[1], [2, 2, 3, 6, 6]);
    // do lado direito, a trilha aparece como o combo é escrito: a frente é →
    assert_eq!(dirs[2], [2, 2, 3, 6, 6]);
    assert!(f.attempts.iter().all(|a| a.executed.iter().filter(|e| !e.press.is_empty()).count() == 2));
}

#[test]
fn a_trilha_de_uma_tentativa_tem_teto_e_guarda_o_fim() {
    // balança a alavanca sem parar entre o primeiro golpe e o erro
    let mut e = vec![d(0.0, 2), p(1.0, 2, &[MK])];
    e.extend((0..60).map(|i| d(2.0 + f64::from(i) * 0.2, if i % 2 == 0 { 5 } else { 4 })));
    e.push(p(15.0, 4, &[HP]));
    let f = fight("2MK > 236HP", &e, 200.0);
    let trail = &f.attempts[0].executed;
    assert_eq!(trail.len(), MAX_EXECUTED);
    assert_eq!(trail.last().map(|e| e.press.clone()), Some(vec![HP]));
}

#[test]
fn golpe_solto_de_um_lado_nao_apaga_a_tentativa_do_outro() {
    // o rival cruzou: 6HP de um lado e, logo depois, 6HP do outro com o especial errado
    let e = [d(0.0, 6), p(1.0, 6, &[HP]), d(20.0, 4), p(22.0, 4, &[HP]), d(26.0, 5), p(36.0, 5, &[LP])];
    let f = fight("6HP > 236LP", &e, 300.0);
    assert_eq!(results(&f), [(false, Some(Side::P2))]);
    assert_eq!(f.attempts[0].attempt.broke, Some(Break::Motion));
}
