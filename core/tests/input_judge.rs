use sf6_core::data::all_combos;
use sf6_core::input::combo::{Link, parse_combo};
use sf6_core::input::judge::{StepStatus, judge};
use sf6_core::input::recorder::Recorder;
use sf6_core::input::types::{Button, Control, Entry, InputEvent};

use Button::*;
use StepStatus::*;

fn d(t: f64, dir: u8) -> Entry {
    Entry { t, dir, press: vec![], ..Entry::default() }
}
fn p(t: f64, dir: u8, press: &[Button]) -> Entry {
    Entry { t, dir, press: press.to_vec(), ..Entry::default() }
}
fn statuses(v: &sf6_core::input::judge::Verdict) -> Vec<StepStatus> {
    v.steps.iter().map(|s| s.status).collect()
}

#[test]
fn cria_um_passo_por_golpe() {
    let labels: Vec<String> = parse_combo("2LK ~ 2LP > 214LK").into_iter().map(|s| s.label).collect();
    assert_eq!(labels, ["2LK", "2LP", "214LK"]);
}

#[test]
fn marca_condicoes_da_luta_como_nao_verificaveis() {
    let steps: Vec<(String, bool)> =
        parse_combo("5MP > HJC 5HP").into_iter().map(|s| (s.label, s.verifiable)).collect();
    assert_eq!(steps, [("5MP".to_string(), true), ("HJC".to_string(), false), ("5HP".to_string(), true)]);
}

#[test]
fn golpe_aereo_e_verificavel() {
    let s = &parse_combo("j.HP, 5HK")[0];
    assert_eq!((s.label.as_str(), s.verifiable), ("j.HP", true));
}

#[test]
fn direcao_do_pulo_fica_antes_do_golpe_aereo() {
    let steps: Vec<(String, bool)> =
        parse_combo("PC DI, 8 j.HK, 236KK").into_iter().map(|s| (s.label, s.verifiable)).collect();
    let labels: Vec<&str> = steps.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(labels, ["PC", "DI", "8", "j.HK", "236KK"]);
    assert!(!steps[2].1 && steps[3].1, "o pulo é conferido junto do golpe aéreo");
}

#[test]
fn atraso_vai_junto_do_golpe_atrasado() {
    let labels: Vec<String> = parse_combo("236KK ~ dl.6HK, KK").into_iter().map(|s| s.label).collect();
    assert_eq!(labels, ["236KK", "dl.6HK", "KK"]);
    let labels: Vec<String> = parse_combo("9, dl. j.HK").into_iter().map(|s| s.label).collect();
    assert_eq!(labels, ["9", "dl. j.HK"]);
}

#[test]
fn atraso_nao_muda_o_que_e_julgado() {
    let s = &parse_combo("236KK ~ dl.6HK")[1];
    assert_eq!((s.motion.as_str(), s.buttons.as_str(), s.verifiable), ("6", "HK", true));
}

fn hadoken() -> Vec<sf6_core::input::combo::Step> {
    parse_combo("2MK > 236HP")
}

#[test]
fn aprova_o_combo_feito_certo() {
    let v = judge(&hadoken(), &[d(0.0, 2), p(10.0, 2, &[MK]), d(60.0, 3), d(90.0, 6), p(110.0, 6, &[HP])], None);
    assert_eq!(statuses(&v), [Ok, Ok]);
    assert!(v.success && v.done);
}

#[test]
fn aponta_a_diagonal_que_faltou() {
    let v = judge(&hadoken(), &[d(0.0, 2), p(10.0, 2, &[MK]), d(90.0, 6), p(110.0, 6, &[HP])], None);
    assert_eq!(v.steps[1].status, Fail);
    assert!(v.steps[1].reason.as_deref().unwrap().contains('↘'));
    assert!(!v.success);
}

#[test]
fn aponta_o_botao_errado() {
    let v = judge(&hadoken(), &[d(0.0, 2), p(10.0, 2, &[MK]), d(60.0, 3), d(90.0, 6), p(110.0, 6, &[MP])], None);
    assert_eq!(v.steps[1].status, Fail);
    assert_eq!(v.steps[1].reason.as_deref(), Some("Botão errado: esperado HP, veio MP."));
}

#[test]
fn reprova_quando_demora_demais_entre_golpes() {
    let v = judge(&hadoken(), &[d(0.0, 2), p(10.0, 2, &[MK]), d(900.0, 3), d(950.0, 6), p(1010.0, 6, &[HP])], None);
    assert_eq!(v.steps[1].status, Fail);
    assert!(v.steps[1].reason.as_deref().unwrap().starts_with("Demorou"));
}

#[test]
fn reprova_por_demora_quando_o_proximo_golpe_nao_vem() {
    let v = judge(&hadoken(), &[d(0.0, 2), p(10.0, 2, &[MK])], Some(1200.0));
    assert_eq!(v.steps[1].status, Fail);
    assert!(v.done);
}

#[test]
fn deixa_pendente_enquanto_o_combo_esta_em_andamento() {
    let v = judge(&hadoken(), &[d(0.0, 2), p(10.0, 2, &[MK])], Some(300.0));
    assert_eq!(statuses(&v), [Ok, Pending]);
    assert!(!v.done);
    assert_eq!(v.started_at, Some(10.0));
}

#[test]
fn aceita_rasteira_com_diagonal_para_baixo() {
    assert!(judge(&parse_combo("2MK"), &[d(0.0, 1), p(10.0, 1, &[MK])], None).success);
}

#[test]
fn valida_carga() {
    let boom = parse_combo("[4]6P");
    assert!(judge(&boom, &[d(0.0, 4), d(700.0, 6), p(720.0, 6, &[LP])], None).success);
    let curto = judge(&boom, &[d(0.0, 4), d(200.0, 6), p(220.0, 6, &[LP])], None);
    assert_eq!(curto.steps[0].status, Fail);
    assert_eq!(curto.steps[0].reason.as_deref(), Some("Carga curta em ←: 12 de 40 frames."));
}

#[test]
fn exige_dois_socos_para_pp() {
    let lariat = parse_combo("PP");
    assert!(judge(&lariat, &[p(0.0, 5, &[LP, MP])], None).success);
    assert!(!judge(&lariat, &[p(0.0, 5, &[LP])], None).success);
}

#[test]
fn confere_o_drive_rush_no_meio_do_combo() {
    let v = judge(
        &parse_combo("5MP > DR 5HP"),
        &[p(0.0, 5, &[MP]), p(80.0, 5, &[MP, MK]), d(100.0, 6), d(180.0, 5), p(300.0, 5, &[HP])],
        None,
    );
    assert_eq!(statuses(&v), [Ok, Ok, Ok]);
    assert!(v.success);
}

#[test]
fn ignora_apertos_soltos_antes_do_primeiro_golpe_e_comeca_nova_tentativa() {
    let v = judge(
        &hadoken(),
        &[p(0.0, 5, &[LP]), d(100.0, 2), p(110.0, 2, &[MK]), d(160.0, 3), d(190.0, 6), p(210.0, 6, &[HP])],
        None,
    );
    assert!(v.success);
}

#[test]
fn avalia_giro_de_360() {
    let spd = parse_combo("360P");
    assert!(judge(&spd, &[d(0.0, 6), d(40.0, 2), d(80.0, 4), d(120.0, 8), p(150.0, 8, &[LP])], None).success);
    assert!(!judge(&spd, &[d(0.0, 6), d(40.0, 2), p(60.0, 2, &[LP])], None).success);
}

#[test]
fn todo_combo_do_app_tem_ao_menos_um_passo_verificavel() {
    for c in all_combos() {
        assert!(parse_combo(&c.combo.input).iter().any(|s| s.verifiable), "{}", c.combo.id);
    }
}

#[test]
fn combo_sem_passo_verificavel_fica_todo_nao_verificado() {
    let v = judge(&parse_combo("PC HJC"), &[], None);
    assert_eq!(statuses(&v), [Skip, Skip]);
    assert!(v.done && !v.success);
}

/// Cada item: (ms desde o anterior, controle, apertou?). Passa pelo gravador, como na tela de Treino.
fn play(seq: &[(f64, Control, bool)]) -> Vec<Entry> {
    let mut r = Recorder::new(true);
    let mut t = 1000.0;
    for &(dt, control, down) in seq {
        t += dt;
        r.feed(&InputEvent { t, control, down });
    }
    r.entries().to_vec()
}

use Control as C;
const DN: bool = true;
const UP: bool = false;

fn dp_tail(rest: &[(f64, Control, bool)]) -> Vec<Entry> {
    let mut seq = vec![
        (0.0, C::MP, DN),
        (10.0, C::MP, UP),
        (150.0, C::Down, DN),
        (20.0, C::MP, DN),
        (10.0, C::MP, UP),
        (20.0, C::Down, UP),
    ];
    seq.extend_from_slice(rest);
    play(&seq)
}

#[test]
fn aceita_o_shoryuken_6363() {
    let e = dp_tail(&[
        (10.0, C::Right, DN),
        (20.0, C::Down, DN),
        (20.0, C::Down, UP),
        (20.0, C::Down, DN),
        (10.0, C::HP, DN),
    ]);
    assert_eq!(statuses(&judge(&parse_combo("5MP, 2MP > 623HP"), &e, None)), [Ok, Ok, Ok]);
}

#[test]
fn aceita_o_atalho_323_do_shoryuken_saindo_agachado() {
    let e = play(&[
        (0.0, C::MP, DN),
        (10.0, C::MP, UP),
        (150.0, C::Down, DN),
        (20.0, C::MP, DN),
        (10.0, C::MP, UP),
        (20.0, C::Right, DN),
        (20.0, C::Right, UP),
        (20.0, C::Right, DN),
        (10.0, C::HP, DN),
    ]);
    assert_eq!(statuses(&judge(&parse_combo("5MP, 2MP > 623HP"), &e, None)), [Ok, Ok, Ok]);
}

#[test]
fn ainda_recusa_o_shoryuken_sem_a_frente_nem_a_diagonal() {
    let e = dp_tail(&[(10.0, C::Down, DN), (20.0, C::Down, UP), (10.0, C::HP, DN)]);
    assert_eq!(judge(&parse_combo("5MP, 2MP > 623HP"), &e, None).steps[2].status, Fail);
}

#[test]
fn a_carga_para_baixo_solta_na_diagonal_para_cima_tambem_vale() {
    let e = play(&[
        (0.0, C::Left, DN),
        (0.0, C::Down, DN),
        (10.0, C::LK, DN),
        (10.0, C::LK, UP),
        (200.0, C::LP, DN),
        (10.0, C::LP, UP),
        (500.0, C::Down, UP),
        (5.0, C::Up, DN),
        (10.0, C::LK, DN),
    ]);
    assert_eq!(statuses(&judge(&parse_combo("2LK 2LP, [2]8LK"), &e, None)), [Ok, Ok, Ok]);
}

#[test]
fn agarrao_lp_lk_nao_abre_tentativa_de_combo_que_comeca_em_lp() {
    let e = play(&[(0.0, C::LP, DN), (5.0, C::LK, DN)]);
    assert_eq!(judge(&parse_combo("2LP, 2LP > 214HK"), &e, Some(5000.0)).started_at, None);
}

#[test]
fn lp_e_mp_juntos_com_mudanca_de_direcao_no_meio_ainda_contam_como_pp() {
    let e = play(&[
        (0.0, C::Down, DN),
        (10.0, C::MP, DN),
        (60.0, C::Right, DN),
        (30.0, C::Down, UP),
        (10.0, C::LP, DN),
        (10.0, C::Right, UP),
        (20.0, C::MP, DN),
    ]);
    assert_eq!(statuses(&judge(&parse_combo("2MP > 236PP"), &e, None)), [Ok, Ok]);
}

#[test]
fn super_art_por_comando_e_conferido() {
    let s = &parse_combo("6HP > 236236P")[1];
    assert_eq!((s.label.as_str(), s.verifiable), ("236236P", true));
}

#[test]
fn o_22_continua_exato() {
    let v = judge(&parse_combo("22K"), &[d(0.0, 1), d(30.0, 2), p(50.0, 2, &[MK])], None);
    assert_eq!(v.steps[0].status, Fail);
}

#[test]
fn depois_do_drive_rush_o_botao_errado_mostra_o_motivo_certo() {
    let v = judge(
        &parse_combo("2MK > DR 5HP"),
        &[d(0.0, 2), p(10.0, 2, &[MK]), d(30.0, 5), p(40.0, 5, &[MP, MK]), p(300.0, 5, &[MP])],
        Some(3000.0),
    );
    assert_eq!(v.steps[2].status, Fail);
    assert!(v.steps[2].reason.as_deref().unwrap().contains("Botão errado"));
}

#[test]
fn o_mp_mk_do_drive_rush_cancel_nao_conta_como_o_golpe_seguinte() {
    let v = judge(
        &parse_combo("2MK > DRC 5MP > 236HP"),
        &[
            d(0.0, 2),
            p(10.0, 2, &[MK]),
            d(30.0, 5),
            p(40.0, 5, &[MP, MK]),
            p(300.0, 5, &[MP]),
            d(400.0, 2),
            d(430.0, 3),
            d(460.0, 6),
            p(480.0, 6, &[HP]),
        ],
        None,
    );
    assert_eq!(statuses(&v), [Ok, Ok, Ok, Ok]);
}

#[test]
fn depois_do_drive_rush_um_passo_generico_p_nao_e_confundido_com_o_mp_mk() {
    let v = judge(
        &parse_combo("2MK > DR 236P"),
        &[
            d(0.0, 2),
            p(10.0, 2, &[MK]),
            d(30.0, 5),
            p(40.0, 5, &[MP, MK]),
            d(300.0, 2),
            d(330.0, 3),
            d(360.0, 6),
            p(380.0, 6, &[LP]),
        ],
        None,
    );
    assert_eq!(statuses(&v), [Ok, Ok, Ok]);
}

#[test]
fn na_pausa_as_direcoes_sao_acompanhadas_sem_entrar_no_historico() {
    let mut r = Recorder::new(true);
    r.track(&InputEvent { t: 1000.0, control: C::Down, down: true });
    r.track(&InputEvent { t: 1010.0, control: C::Right, down: true });
    r.track(&InputEvent { t: 1020.0, control: C::Right, down: false });
    assert!(r.entries().is_empty(), "pausado não grava nada");
    // ↓ ficou segurado durante a pausa: o soco depois dela sai como 2MP, e soltar ↓ volta ao neutro
    r.feed(&InputEvent { t: 1100.0, control: C::MP, down: true });
    r.feed(&InputEvent { t: 1200.0, control: C::Down, down: false });
    let e = r.entries();
    assert_eq!((e[0].dir, e[0].press.clone()), (2, vec![Button::MP]));
    assert_eq!(e[1].dir, 5);
}

#[test]
fn aceita_o_shoryuken_636_no_teclado() {
    let e = play(&[(0.0, C::Right, DN), (40.0, C::Down, DN), (40.0, C::Down, UP), (30.0, C::HP, DN)]);
    assert_eq!(statuses(&judge(&parse_combo("623HP"), &e, None)), [Ok]);
}

#[test]
fn ignora_double_tap_no_link_para_outro_botao() {
    let e = play(&[(0.0, C::MP, DN), (10.0, C::MP, UP), (60.0, C::MP, DN), (10.0, C::MP, UP), (120.0, C::HP, DN)]);
    assert_eq!(statuses(&judge(&parse_combo("5MP, 5HP"), &e, None)), [Ok, Ok]);
}

/// O histórico tal como o juiz o vê logo depois de cada evento, com o relógio daquele instante.
fn live(input: &str, seq: &[(f64, Control, bool)]) -> Vec<sf6_core::input::judge::Verdict> {
    let steps = parse_combo(input);
    (1..=seq.len())
        .map(|n| {
            let t = 1000.0 + seq[..n].iter().map(|s| s.0).sum::<f64>();
            judge(&steps, &play(&seq[..n]), Some(t))
        })
        .collect()
}

#[test]
fn o_primeiro_botao_de_um_golpe_de_dois_nao_reprova_antes_do_segundo_chegar() {
    // no teclado, KK nunca chega no mesmo instante: LK vem, e MK uns milissegundos depois
    let seq = [
        (0.0, C::MP, DN),
        (100.0, C::Down, DN),
        (30.0, C::Left, DN),
        (30.0, C::Down, UP),
        (20.0, C::LK, DN),
        (12.0, C::MK, DN),
    ];
    let all = live("5MP > 214KK", &seq);
    assert!(all.iter().all(|v| v.finished.is_empty()), "nada termina enquanto o golpe está saindo");
    let v = judge(&parse_combo("5MP > 214KK"), &play(&seq), Some(1300.0));
    assert!(v.success);
    assert_eq!(v.finished.len(), 1);
}

#[test]
fn golpe_que_espera_o_segundo_botao_nao_conta_como_demora() {
    let v = judge(&parse_combo("5MP, 5HP"), &[p(0.0, 5, &[MP]), p(890.0, 5, &[HP])], Some(905.0));
    assert!(!v.done);
}

#[test]
fn recomecar_o_combo_no_meio_vale_como_tentativa_nova() {
    let combo = parse_combo("5MP, 2HP");
    let e = [p(0.0, 5, &[MP]), p(300.0, 5, &[MP]), d(500.0, 2), p(520.0, 2, &[HP])];
    let v = judge(&combo, &e, None);
    assert!(v.success, "o segundo 5MP abre a tentativa que deu certo");
    let got: Vec<(f64, bool)> = v.finished.iter().map(|a| (a.started_at, a.success)).collect();
    assert_eq!(got, [(0.0, false), (300.0, true)], "a tentativa quebrada também conta");
    let v = judge(&combo, &e[..2], None);
    assert!(!v.done);
    assert!(v.restarted_after.as_deref().unwrap().contains("Botão errado"));
}

#[test]
fn um_movimento_nao_vale_para_dois_golpes() {
    let e = [d(0.0, 2), d(30.0, 3), d(60.0, 6), p(80.0, 6, &[LP]), p(250.0, 6, &[HP])];
    assert_eq!(judge(&parse_combo("236LP, 236HP"), &e, None).steps[1].status, Fail);
    let mut e = e[..4].to_vec();
    e.extend([d(300.0, 2), d(330.0, 3), d(360.0, 6), p(380.0, 6, &[HP])]);
    assert!(judge(&parse_combo("236LP, 236HP"), &e, None).success);
}

#[test]
fn a_mesma_carga_nao_vale_para_dois_golpes() {
    let e = [d(0.0, 4), d(700.0, 6), p(720.0, 6, &[LP]), p(850.0, 6, &[HP])];
    assert_eq!(judge(&parse_combo("[4]6LP, [4]6HP"), &e, None).steps[1].status, Fail);
}

#[test]
fn depois_do_super_e_do_drive_impact_ha_tempo_para_a_animacao() {
    let e = [p(0.0, 5, &[HP]), p(200.0, 5, &[LP]), p(4500.0, 5, &[MP])];
    assert!(judge(&parse_combo("5HP > SA2, 5MP"), &e, None).success);
    let e = [p(0.0, 5, &[HP]), p(200.0, 5, &[HP, HK]), p(2000.0, 5, &[MP])];
    assert!(judge(&parse_combo("5HP > DI, 5MP"), &e, None).success);
}

#[test]
fn dois_socos_num_especial_de_um_soco_e_a_versao_od() {
    let e = [d(0.0, 2), d(30.0, 3), d(60.0, 6), p(80.0, 6, &[LP, MP])];
    let v = judge(&parse_combo("236LP"), &e, None);
    assert!(v.steps[0].reason.as_deref().unwrap().contains("OD"));
    assert!(judge(&parse_combo("236PP"), &e, None).success);
}

#[test]
fn golpe_em_pe_nao_sai_pulando() {
    let v = judge(&parse_combo("5HP"), &[d(0.0, 9), p(10.0, 9, &[HP])], None);
    assert_eq!(v.steps[0].reason.as_deref(), Some("Esse golpe é em pé: solte o ↑."));
}

#[test]
fn cada_golpe_certo_traz_o_tempo_desde_o_anterior() {
    let v = judge(&parse_combo("5MP > DR 5HP"), &[p(0.0, 5, &[MP]), p(80.0, 5, &[MP, MK]), p(300.0, 5, &[HP])], None);
    assert_eq!(v.steps.iter().map(|s| s.gap).collect::<Vec<_>>(), [None, Some(80.0), Some(220.0)]);
}

#[test]
fn soltar_a_carga_durante_a_pausa_nao_deixa_a_carga_valendo() {
    let mut r = Recorder::new(true);
    r.feed(&InputEvent { t: 1000.0, control: C::Left, down: true });
    r.track(&InputEvent { t: 1100.0, control: C::Left, down: false });
    r.sync();
    r.feed(&InputEvent { t: 5010.0, control: C::Right, down: true });
    r.feed(&InputEvent { t: 5020.0, control: C::LP, down: true });
    assert!(!judge(&parse_combo("[4]6P"), r.entries(), None).success);
}

#[test]
fn zerar_segurando_a_direcao_continua_a_carga_dali() {
    let mut r = Recorder::new(true);
    r.feed(&InputEvent { t: 1000.0, control: C::Left, down: true });
    r.reset();
    r.sync();
    r.sync();
    assert_eq!(r.entries().len(), 1, "só grava quando a direção está diferente");
    r.feed(&InputEvent { t: 1800.0, control: C::Right, down: true });
    r.feed(&InputEvent { t: 1801.0, control: C::Left, down: false });
    r.feed(&InputEvent { t: 1810.0, control: C::LP, down: true });
    assert!(judge(&parse_combo("[4]6P"), r.entries(), None).success);
}

#[test]
fn o_movimento_da_tentativa_anterior_nao_vale_para_a_seguinte() {
    // 2MK > 236HP certo e, logo depois, de novo sem a diagonal
    let e = play(&[
        (0.0, C::Down, DN),
        (5.0, C::MK, DN),
        (140.0, C::Right, DN),
        (2.0, C::Down, UP),
        (3.0, C::HP, DN),
        (4.0, C::Right, UP),
        (150.0, C::Down, DN),
        (5.0, C::MK, DN),
        (140.0, C::Down, UP),
        (2.0, C::Right, DN),
        (3.0, C::HP, DN),
    ]);
    let v = judge(&hadoken(), &e, None);
    assert_eq!(v.finished.iter().map(|a| a.success).collect::<Vec<_>>(), [true, false]);
    assert!(v.steps[1].reason.as_deref().unwrap().contains('↘'));
}

#[test]
fn passo_que_o_leitor_nao_confere_diz_por_que() {
    let why =
        |input: &str| -> Vec<Option<&'static str>> { parse_combo(input).iter().map(|s| s.unread_reason()).collect() };
    assert_eq!(why("2MK > 236P"), [None, None]);
    let mixed = why("PC DI, 8 j.HK, 236236P, 5MP");
    assert!(mixed[0].unwrap().contains("mecânica ou condição"));
    assert!(mixed[2].unwrap().contains("direção solta"));
    assert_eq!([mixed[1], mixed[3], mixed[4], mixed[5]], [None; 4]);
}

#[test]
fn todo_passo_dos_combos_ou_e_conferido_ou_diz_por_que_nao() {
    for c in all_combos() {
        for s in parse_combo(&c.combo.input) {
            assert_eq!(s.verifiable, s.unread_reason().is_none(), "{}: {}", c.combo.id, s.label);
        }
    }
}

#[test]
fn a_tentativa_terminada_diz_em_que_passo_quebrou() {
    let steps = parse_combo("5LP, 5MP, 5HP");
    // LP, MP e o botão errado; depois, só o LP e nada mais; e uma inteira
    let entries = [
        p(0.0, 5, &[LP]),
        p(200.0, 5, &[MP]),
        p(400.0, 5, &[LK]),
        p(3000.0, 5, &[LP]),
        p(6000.0, 5, &[LP]),
        p(6200.0, 5, &[MP]),
        p(6400.0, 5, &[HP]),
    ];
    let v = judge(&steps, &entries, Some(7000.0));
    assert_eq!(v.finished.iter().map(|a| a.failed_step).collect::<Vec<_>>(), [Some(2), Some(1), None]);

    // o primeiro golpe com o movimento errado também é uma quebra, no primeiro passo
    let hadoken = parse_combo("236P, 5HP");
    let v = judge(&hadoken, &[p(0.0, 5, &[LP])], Some(1000.0));
    assert_eq!(v.finished.iter().map(|a| a.failed_step).collect::<Vec<_>>(), [Some(0)]);
}

#[test]
fn o_repique_do_botao_nao_gasta_o_golpe_seguinte() {
    let steps = parse_combo("5LP~LP > 236HP");
    let e = |second: f64| {
        let end = second + 200.0;
        vec![
            p(0.0, 5, &[LP]),
            p(35.0, 5, &[LP]),
            p(second, 5, &[LP]),
            d(end - 60.0, 2),
            d(end - 40.0, 3),
            d(end - 20.0, 6),
            p(end, 6, &[HP]),
        ]
    };
    assert!(judge(&steps, &e(230.0), None).success);
    // sem aperto sobrando, o rápido vale: no teclado dá para apertar assim
    let fast = parse_combo("5LP~LP~LP");
    assert!(judge(&fast, &[p(0.0, 5, &[LP]), p(50.0, 5, &[LP]), p(100.0, 5, &[LP])], None).success);
}

#[test]
fn botao_segurado_e_um_golpe_so() {
    let steps = parse_combo("PC 5HK~[HP] > 214KK");
    let labels: Vec<&str> = steps.iter().map(|s| s.label.as_str()).collect();
    assert_eq!(labels, ["PC", "5HK", "[HP]", "214KK"]);
    assert_eq!((steps[2].buttons.as_str(), steps[2].verifiable, steps[2].link), ("HP", true, Link::Chain));
    let steps = parse_combo("236[HP], 5HP");
    assert_eq!((steps[0].label.as_str(), steps[0].motion.as_str(), steps.len()), ("236[HP]", "236", 2));
    // a carga continua sendo direção
    assert_eq!(parse_combo("[4]6HP")[0].motion, "[4]6");
}

#[test]
fn o_historico_nunca_anda_para_tras() {
    let mut r = Recorder::new(true);
    let feed = |r: &mut Recorder, t, control, down| r.feed(&InputEvent { t, control, down });
    feed(&mut r, 100.0, Control::Down, true);
    feed(&mut r, 90.0, Control::Right, true);
    feed(&mut r, 95.0, Control::HP, true);
    assert_eq!(r.entries().iter().map(|e| e.t).collect::<Vec<_>>(), [100.0, 100.0, 100.0]);
}
