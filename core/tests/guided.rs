//! Treino guiado: ritmo, trecho, mistura, confirmação, direção no Drive Rush e aviso de versão.
use sf6_core::confirm::{Outcome, Round, Score, decision, review, signal_after, time_to_decide};
use sf6_core::data::{Combo, characters};
use sf6_core::history::{History, Tempo};
use sf6_core::hud::Mode;
use sf6_core::input::combo::{Link, Step, parse_combo, parse_combo_for};
use sf6_core::input::judge::{Break, Verdict, judge};
use sf6_core::input::log::FRAME_MS;
use sf6_core::input::types::{Button, Entry};
use sf6_core::mix::{Mix, draw, known};
use sf6_core::piece::{around, cut, label, pieces};
use sf6_core::rhythm::{Beat, Source, rhythm};
use sf6_core::version::{Updates, read_latest};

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
fn steps_of(fighter: &str, input: &str) -> Vec<Step> {
    parse_combo_for(characters().iter().find(|c| c.id == fighter).unwrap(), input)
}
fn frames_of(beats: &[Beat]) -> Vec<u32> {
    beats.iter().map(|b| b.frames).collect()
}

// ---------- Drive Rush ----------

/// `2MK > DRC > 5HP` com a direção `dir` segurada no MP+MK.
fn rush(dir: u8) -> Vec<Entry> {
    vec![d(0.0, 2), p(1.0, 2, &[MK]), d(10.0, dir), p(14.0, dir, &[MP, MK]), d(16.0, 5), p(38.0, 5, &[HP])]
}

#[test]
fn tras_segurado_nao_da_drive_rush() {
    let steps = parse_combo("2MK > DRC > 5HP");
    for dir in [1, 4, 7] {
        let v = judge(&steps, &rush(dir), Some(400.0 * FRAME_MS));
        assert!(v.done && !v.success);
        assert_eq!(v.finished[0].failed_step, Some(1));
        assert_eq!(
            v.causes[0].as_ref().map(ToString::to_string).as_deref(),
            Some("Trás segurado: o Drive Rush não sai."),
            "{dir}"
        );
    }
}

#[test]
fn neutro_e_frente_valem_e_baixo_so_avisa() {
    let steps = parse_combo("2MK > DRC > 5HP");
    for (dir, hint) in [(5, false), (6, false), (2, true), (3, true)] {
        let v = judge(&steps, &rush(dir), Some(400.0 * FRAME_MS));
        assert!(v.success, "{dir}: {:?}", v.steps);
        assert_eq!(v.steps[1].hint.is_some(), hint, "{dir}");
        assert!(v.steps[0].hint.is_none() && v.steps[2].hint.is_none());
    }
}

#[test]
fn soltar_tras_e_apertar_de_novo_a_tempo_vale() {
    let steps = parse_combo("2MK > DRC > 5HP");
    let mut e = rush(4);
    e.truncate(4);
    e.extend([d(18.0, 5), p(22.0, 5, &[MP, MK]), p(44.0, 5, &[HP])]);
    assert!(judge(&steps, &e, None).success);
}

#[test]
fn drive_rush_que_nao_corta_golpe_aceita_qualquer_direcao() {
    let e = [d(0.0, 4), p(2.0, 4, &[MP, MK]), d(6.0, 5), p(24.0, 5, &[HP])];
    let v = judge(&parse_combo("DR 5HP"), &e, None);
    assert!(v.success && v.steps[0].hint.is_none());
}

// ---------- ritmo ----------

#[test]
fn ritmo_vem_dos_dados_do_golpe_anterior() {
    // 5MP do Ryu: 20 frames mais 11 de pausa; 2MP cancela no fim da pausa (6 + 11)
    let beats = rhythm("ryu", &steps_of("ryu", "5MP, 2MP > 623HP"), None).unwrap();
    assert_eq!(frames_of(&beats), [0, 31, 17]);
    assert!(beats.iter().all(|b| b.source == Source::Game));
}

#[test]
fn acerto_confirmado_vence_e_o_costume_so_completa() {
    let steps = steps_of("ryu", "5MP, 2MP > 623HP");
    let gaps = vec![None, Some(35.0 * FRAME_MS), Some(14.0 * FRAME_MS)];
    let confirmed = Tempo { gaps: gaps.clone(), confirmed: true };
    assert_eq!(frames_of(&rhythm("ryu", &steps, Some(&confirmed)).unwrap()), [0, 35, 14]);
    // quem costuma apertar cedo não pode ouvir o próprio erro
    let habit = Tempo { gaps, confirmed: false };
    assert_eq!(frames_of(&rhythm("ryu", &steps, Some(&habit)).unwrap()), [0, 31, 17]);
    let unknown = parse_combo("5MP, 2MP > 623HP");
    assert_eq!(frames_of(&rhythm("ninguem", &unknown, Some(&habit)).unwrap()), [0, 35, 14]);
    assert_eq!(rhythm("ninguem", &unknown, None), None);
}

#[test]
fn todo_ritmo_ensinado_passa_no_juiz_pelo_tempo() {
    let (mut taught, mut known_beats, mut beats_total) = (0, 0, 0);
    for c in characters() {
        for combo in &c.combos {
            let steps = parse_combo_for(c, &combo.input);
            let Some(beats) = rhythm(&c.id, &steps, None) else { continue };
            taught += 1;
            for b in beats.iter().skip(1) {
                beats_total += 1;
                known_beats += usize::from(b.source == Source::Game);
                assert!((6..=200).contains(&b.frames), "{} {}: {b:?}", combo.id, combo.input);
                if let Some(last) = steps[b.step].late_after {
                    assert!(b.frames < last, "{} {}: {b:?} depois de {last}", combo.id, combo.input);
                }
            }
        }
    }
    assert!(taught >= 280, "{taught}");
    assert!(known_beats * 10 >= beats_total * 7, "{known_beats} de {beats_total}");
}

#[test]
fn golpe_lento_da_tempo_de_ligar() {
    // o 6HK do Zangief leva 66 frames (1,1 s): antes o app já tinha reprovado
    let steps = steps_of("zangief", "6HK, 3MP > PP");
    let e = [d(0.0, 6), p(1.0, 6, &[HK]), d(40.0, 3), p(68.0, 3, &[MP]), p(84.0, 5, &[LP, MP])];
    let v = judge(&steps, &e, Some(90.0 * FRAME_MS));
    assert!(v.success, "{:?}", v.steps);
    // mas quem para continua errando
    assert!(judge(&steps, &e[..2], Some(95.0 * FRAME_MS)).done);
    assert!(!judge(&steps, &e[..2], Some(70.0 * FRAME_MS)).done);
}

/// Toca o combo no ritmo ensinado, com as direções nos frames logo antes de cada botão.
#[test]
fn quem_segue_o_ritmo_nunca_ouve_que_demorou() {
    for c in characters() {
        for combo in &c.combos {
            let steps = parse_combo_for(c, &combo.input);
            let Some(beats) = rhythm(&c.id, &steps, None) else { continue };
            for b in beats.iter().skip(1).filter(|b| b.source == Source::Game) {
                let only = &steps[b.step];
                let limit = only.after.map_or(54, |over| over + 24).max(54);
                assert!(b.frames < limit, "{} {}: {b:?}", combo.id, combo.input);
            }
        }
    }
}

// ---------- trecho ----------

#[test]
fn trecho_leva_o_golpe_de_antes_e_o_que_ele_precisa() {
    let steps = parse_combo("5MP, 2MP > 623HP");
    assert_eq!(pieces(&steps), [(0, 1), (1, 2)]);
    assert_eq!(around(&steps, 0), None);
    // depois de um Drive Rush, o trecho começa no golpe que ele corta
    let rush = parse_combo("5MP, 2MK > DRC > 5HP, 2MP");
    assert_eq!(pieces(&rush), [(0, 1), (1, 2), (1, 3), (3, 4)]);
    // a sequência não começa pelo meio
    let chain = parse_combo("2MK, 5MP~LK~HK");
    assert_eq!(pieces(&chain), [(0, 1), (1, 2), (1, 3)]);
    // de dois golpes, o trecho seria o combo
    assert!(pieces(&parse_combo("2MK > 236HP")).is_empty());
    assert_eq!((label((1, 2)), label((1, 3))), ("Passos 2 e 3".to_owned(), "Passos 2 a 4".to_owned()));
}

#[test]
fn trecho_cortado_e_julgado_sozinho() {
    let steps = cut(&parse_combo("5MP, 2MP > 623HP"), (1, 2));
    assert_eq!((steps.len(), steps[0].link, steps[0].late_after), (2, Link::Loose, None));
    let e = [d(0.0, 2), p(1.0, 2, &[MP]), d(6.0, 6), d(8.0, 2), d(10.0, 3), p(12.0, 3, &[HP])];
    assert!(judge(&steps, &e, None).success);
}

// ---------- mistura ----------

#[test]
fn mistura_so_combos_sabidos_e_nao_repete_o_mesmo() {
    let combos: Vec<&Combo> = characters().iter().find(|c| c.id == "ryu").unwrap().combos.iter().take(4).collect();
    let mut history = History::default();
    history.record(&combos[2].id, 20_000, Mode::Train, true, 10);
    history.record(&combos[3].id, 20_000, Mode::Train, true, 9);
    let pool = known(&combos, |id| id == combos[0].id, &history);
    assert_eq!(pool.iter().map(|c| &c.id).collect::<Vec<_>>(), [&combos[0].id, &combos[2].id]);

    for roll in [0.0, 0.3, 0.99, 1.0] {
        assert_ne!(draw(&combos, &combos[1].id, roll).unwrap().id, combos[1].id);
    }
    assert_eq!(draw(&combos, "outro", 0.0).unwrap().id, combos[0].id);
    assert_eq!(draw(&combos, "outro", 0.99).unwrap().id, combos[3].id);
    assert!(draw(&combos[..1], &combos[0].id, 0.5).is_none());
}

#[test]
fn mistura_troca_no_acerto_ou_no_segundo_erro_seguido() {
    let mut mix = Mix::default();
    let turns = [true, false, false, false, true, false].map(|ok| mix.count(ok));
    assert_eq!(turns, [true, false, true, false, true, false]);
    assert_eq!((mix.tally.hits, mix.tally.attempts), (2, 6));
}

// ---------- confirmação ----------

/// Os passos até a decisão de `5MP, 2MP > 623HP` e a leitura de quem os fez (com o Shoryuken em `dp`, se houver).
fn played(dp: Option<f64>) -> Verdict {
    let steps = parse_combo("5MP, 2MP > 623HP");
    let mut e = vec![p(0.0, 5, &[MP]), d(28.0, 2), p(31.0, 2, &[MP])];
    if let Some(at) = dp {
        e.extend([d(at - 6.0, 6), d(at - 4.0, 2), d(at - 2.0, 3), p(at, 3, &[HP])]);
    }
    judge(&steps, &e, Some(300.0 * FRAME_MS))
}

fn round(hit: bool, signal: Option<f64>) -> Round {
    Round { started_at: 0.0, hit, signal_at: signal.map(|f| f * FRAME_MS) }
}

#[test]
fn decisao_e_o_primeiro_cancelamento_depois_do_golpe() {
    assert_eq!(decision(&parse_combo("5MP, 2MP > 623HP")), Some(2));
    assert_eq!(decision(&parse_combo("2MK > DRC > 5HP")), Some(1));
    assert_eq!(decision(&parse_combo("5MP, 5MP, 5HP")), None);
    assert_eq!(decision(&parse_combo("DR 5HP > 236HP")), None);
    let steps = steps_of("ryu", "5MP, 2MP > 623HP");
    assert_eq!(signal_after("ryu", &steps), 6);
    // 31 frames até o 2MP, 22 para cancelar, menos os 6 até o primeiro golpe encostar
    assert_eq!(time_to_decide("ryu", &steps), Some(47));
}

#[test]
fn todo_lutador_tem_combo_para_treinar_a_confirmacao() {
    for c in characters().iter().filter(|c| !c.combos.is_empty()) {
        let ready = c.combos.iter().filter(|k| decision(&parse_combo_for(c, &k.input)).is_some()).count();
        assert!(ready > 0, "{}", c.id);
    }
}

#[test]
fn acertou_pede_terminar_e_mede_a_reacao() {
    assert_eq!(review(&round(true, Some(6.0)), &played(Some(46.0))), Some(Outcome::Finished(40)));
    assert_eq!(review(&round(true, Some(6.0)), &played(None)), Some(Outcome::Dropped));
}

#[test]
fn defendeu_pede_segurar() {
    assert_eq!(review(&round(false, Some(6.0)), &played(None)), Some(Outcome::Held));
    assert_eq!(review(&round(false, Some(6.0)), &played(Some(46.0))), Some(Outcome::Unsafe));
}

#[test]
fn especial_com_o_botao_errado_na_defesa_tambem_e_soltar() {
    let steps = parse_combo("2MK > 236HP");
    let special = [p(0.0, 2, &[MK]), d(8.0, 2), d(10.0, 3), d(12.0, 6), p(14.0, 6, &[LP])];
    let v = judge(&steps, &special, None);
    assert_eq!(v.finished[0].broke, Some(Break::Button));
    assert_eq!(review(&round(false, Some(6.0)), &v), Some(Outcome::Unsafe));
    // um botão sem movimento é outra coisa: a pessoa não tentou terminar o combo
    let v = judge(&steps, &[p(0.0, 2, &[MK]), d(4.0, 5), p(14.0, 5, &[LP])], at(100.0));
    assert!(matches!(review(&round(false, Some(6.0)), &v), Some(Outcome::Broken(_))));
}

#[test]
fn sair_antes_do_sinal_nao_e_reacao() {
    assert_eq!(review(&round(true, None), &played(Some(46.0))), Some(Outcome::Guessed));
    assert_eq!(review(&round(true, Some(43.0)), &played(Some(46.0))), Some(Outcome::Guessed));
}

#[test]
fn quebra_antes_da_decisao_nao_conta() {
    let steps = parse_combo("5MP, 2MP > 623HP");
    let v = judge(&steps, &[p(0.0, 5, &[MP])], Some(300.0 * FRAME_MS));
    let outcome = review(&round(false, Some(6.0)), &v).unwrap();
    assert!(matches!(outcome, Outcome::Broken(_)));
    let mut score = Score::default();
    score.count(&round(false, Some(6.0)), &outcome);
    assert_eq!(score, Score::default());
    // rodada em andamento, ou de outra tentativa
    let live = judge(&steps, &[p(0.0, 5, &[MP])], Some(20.0 * FRAME_MS));
    assert_eq!(review(&round(true, None), &live), None);
    assert_eq!(review(&Round { started_at: 9.0, ..round(true, None) }, &v), None);
}

#[test]
fn a_conta_separa_acerto_e_defesa() {
    let mut score = Score::default();
    assert_eq!(score.reaction(), None);
    score.count(&round(true, None), &Outcome::Finished(20));
    score.count(&round(true, None), &Outcome::Finished(25));
    score.count(&round(true, None), &Outcome::Dropped);
    score.count(&round(false, None), &Outcome::Held);
    score.count(&round(false, None), &Outcome::Unsafe);
    assert_eq!((score.hit.hits, score.hit.attempts), (2, 3));
    assert_eq!((score.blocked.hits, score.blocked.attempts), (1, 2));
    assert_eq!(score.reaction(), Some(23));
}

// ---------- versão nova ----------

#[test]
fn versao_nova_compara_numero_a_numero() {
    let seen = |latest: &str| Updates { latest: Some(latest.to_owned()), ..Updates::default() };
    assert_eq!(seen("0.10.0").newer("0.9.3"), Some("0.10.0"));
    assert_eq!(seen("0.3.0").newer("0.3.0"), None);
    assert_eq!(seen("0.2.9").newer("0.3.0"), None);
    assert_eq!(seen("abc").newer("0.3.0"), None);
    assert_eq!(Updates { off: true, ..seen("9.0.0") }.newer("0.3.0"), None);
}

#[test]
fn consulta_uma_vez_por_dia_e_so_se_ligada() {
    let u = Updates { day: Some(10), ..Updates::default() };
    assert!(!u.due(10) && u.due(11) && Updates::default().due(10));
    assert!(!Updates { off: true, ..u.clone() }.due(11));
    assert_eq!(Updates::load(Some(&u.save())), u);
    assert_eq!(Updates::load(Some("{estragado")), Updates::default());
}

#[test]
fn le_a_etiqueta_da_resposta() {
    assert_eq!(read_latest(r#"{"tag_name":"v0.4.0","html_url":"x"}"#).as_deref(), Some("0.4.0"));
    for bad in [r#"{"message":"Not Found"}"#, r#"{"tag_name":"v1<b>"}"#, r#"{"tag_name":"v1.2.3.4"}"#, "", "[]"] {
        assert_eq!(read_latest(bad), None, "{bad}");
    }
}
