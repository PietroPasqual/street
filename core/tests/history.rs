use sf6_core::history::{History, KEEP_DAYS, MIN_HITS, Pace, date_label, load_history, pace, save_history, timed};
use sf6_core::hud::Mode;
use sf6_core::input::combo::parse_combo;
use sf6_core::input::log::FRAME_MS;
use sf6_core::session::Tally;

const HOJE: i32 = 20_809;

fn tally(hits: u32, attempts: u32) -> Tally {
    Tally { attempts, hits }
}

/// Os tempos de um acerto de três golpes, em frames.
fn gaps(a: f64, b: f64) -> Vec<Option<f64>> {
    vec![None, Some(a * FRAME_MS), Some(b * FRAME_MS)]
}

#[test]
fn soma_por_dia_e_separa_treino_de_luta() {
    let mut h = History::default();
    h.record("a", HOJE - 1, Mode::Train, true, 1);
    h.record("a", HOJE, Mode::Train, true, 2);
    h.record("a", HOJE, Mode::Train, false, 0);
    h.record("a", HOJE, Mode::Fight, true, 0);
    let p = h.practice("a").unwrap();
    assert_eq!(p.days().len(), 2);
    let today = p.days()[1];
    assert_eq!((today.day, today.train, today.fight, today.best), (HOJE, tally(1, 2), tally(1, 1), 2));
    assert_eq!(p.total(Mode::Train), tally(2, 3));
    assert_eq!(p.total(Mode::Fight), tally(1, 1));
    assert!(h.practice("b").is_none());
}

#[test]
fn guarda_so_os_ultimos_dias_e_aguenta_relogio_atrasado() {
    let mut h = History::default();
    for d in 0..KEEP_DAYS as i32 + 5 {
        h.record("a", d, Mode::Train, true, 1);
    }
    h.record("a", 10, Mode::Train, true, 1);
    let days: Vec<i32> = h.practice("a").unwrap().days().iter().map(|d| d.day).collect();
    assert_eq!(days.len(), KEEP_DAYS);
    assert!(days.is_sorted());
    assert_eq!(h.practice("a").unwrap().days()[5].train, tally(2, 2), "o dia 10 já existia");
}

#[test]
fn o_costume_e_a_mediana_e_so_vale_com_acertos_que_cheguem() {
    let mut h = History::default();
    for a in [30.0, 31.0, 29.0, 90.0] {
        h.hit("a", &gaps(a, 20.0));
    }
    assert_eq!(h.practice("a").unwrap().tempo(3), None);
    assert_eq!(h.practice("a").unwrap().missing_hits(3), MIN_HITS - 4);
    h.hit("a", &gaps(30.0, 20.0));
    let t = h.practice("a").unwrap().tempo(3).unwrap();
    assert!(!t.confirmed);
    assert_eq!(t.gaps[0], None);
    assert!((t.gaps[1].unwrap() - 30.0 * FRAME_MS).abs() < 1.0, "um acerto fora do ritmo não puxa a referência");
    // o combo mudou de tamanho numa atualização: os tempos velhos não servem
    assert_eq!(h.practice("a").unwrap().tempo(4), None);
}

#[test]
fn o_acerto_confirmado_vence_o_costume_ate_ser_esquecido() {
    let mut h = History::default();
    assert!(!h.confirm("a"), "sem acerto não há o que confirmar");
    for _ in 0..MIN_HITS {
        h.hit("a", &gaps(30.0, 20.0));
    }
    h.hit("a", &gaps(38.0, 20.0));
    assert!(h.confirm("a"));
    h.hit("a", &gaps(30.0, 20.0));
    let t = h.practice("a").unwrap().tempo(3).unwrap();
    assert!(t.confirmed);
    assert!((t.gaps[1].unwrap() - 38.0 * FRAME_MS).abs() < 1.0);
    h.forget_confirmed("a");
    assert!(!h.practice("a").unwrap().tempo(3).unwrap().confirmed);
}

#[test]
fn mudar_a_rota_esquece_o_ritmo_e_apagar_esquece_tudo() {
    let mut h = History::default();
    h.record("meu-x", 100, Mode::Train, true, 1);
    (0..MIN_HITS).for_each(|_| h.hit("meu-x", &gaps(200.0, 300.0)));
    h.confirm("meu-x");
    h.teach("meu-x", 3, 1, 250.0);
    h.forget_rhythm("meu-x");
    let p = h.practice("meu-x").unwrap();
    assert_eq!((p.tempo(3), p.taught(3), p.total(Mode::Train)), (None, 0, tally(1, 1)));
    h.forget("meu-x");
    assert!(h.practice("meu-x").is_none());
}

#[test]
fn cedo_e_tarde_a_partir_de_cinco_frames() {
    let at = |g: f64| pace(g * FRAME_MS, 30.0 * FRAME_MS);
    assert_eq!(at(25.0), Some(Pace::Early(5)));
    assert_eq!(at(26.0), None);
    assert_eq!(at(34.0), None);
    assert_eq!(at(37.0), Some(Pace::Late(7)));
    assert_eq!(Pace::Early(7).text(false), "Cedo: 7f antes do seu costume");
    assert_eq!(Pace::Late(7).text(true), "Tarde: 7f depois do tempo confirmado");
    assert_eq!(Pace::Early(7).text_at(2, false), "Passo 3 cedo: 7f antes do seu costume");
}

#[test]
fn so_avisa_no_golpe_que_espera_o_anterior_acabar() {
    let times = |input: &str| {
        let steps = parse_combo(input);
        (0..steps.len()).map(|i| timed(&steps, i)).collect::<Vec<_>>()
    };
    assert_eq!(times("5MP, 2MP > 236P"), [false, true, false]);
    assert_eq!(times("5HP~HP, 5LP"), [false, false, true]);
    assert_eq!(times("PC, 5HP, 2MP"), [false, false, true], "o golpe que abre não tem anterior");
    assert_eq!(times("2MK > DRC, 5HP, 2HP"), [false, false, false, true]);
}

#[test]
fn para_revisar_so_o_que_foi_treinado_e_esta_parado() {
    let mut h = History::default();
    let mut treina = |id: &str, day: i32, n: u32| (0..n).for_each(|_| h.record(id, day, Mode::Train, true, 1));
    treina("ontem", HOJE - 1, 50);
    treina("pouco", HOJE - 30, 4);
    treina("parado", HOJE - 7, 5);
    treina("mais-treinado", HOJE - 40, 20);
    let list: Vec<(String, i32)> = h.stale(HOJE).into_iter().map(|x| (x.combo_id, x.days)).collect();
    assert_eq!(list, [("mais-treinado".to_owned(), 40), ("parado".to_owned(), 7)]);
    // usar o combo na luta também é treino
    h.record("parado", HOJE, Mode::Fight, true, 0);
    assert_eq!(h.stale(HOJE).len(), 1);
}

#[test]
fn vai_e_volta_e_um_registro_estragado_descarta_so_ele() {
    let mut h = History::default();
    h.record("a", HOJE, Mode::Train, true, 3);
    h.hit("a", &gaps(30.0, 20.0));
    h.confirm("a");
    assert_eq!(load_history(Some(&save_history(&h))), h);
    assert_eq!(load_history(None), History::default());
    assert_eq!(load_history(Some("oi")), History::default());
    let mixed = r#"{"combos":{"a":{"days":[{"day":5,"train":{"attempts":2,"hits":1}},{"day":4,"train":{"attempts":1,"hits":9}}]},"b":7}}"#;
    let h = load_history(Some(mixed));
    assert_eq!(h.practice("a").unwrap().days().len(), 1, "mais acertos que tentativas não existe");
    assert!(h.practice("b").is_none());
}

#[test]
fn a_data_sai_no_formato_daqui() {
    assert_eq!(date_label(0), "01/01");
    assert_eq!(date_label(HOJE), "22/12");
    // 29/02/2028
    assert_eq!(date_label(21_243), "29/02");
}

#[test]
fn dia_repetido_soma_e_dia_estragado_sai_sozinho() {
    let raw = r#"{"combos":{"a":{"days":[
        {"day":5,"train":{"attempts":2,"hits":1},"best":1},{"day":"ontem"},7,
        {"day":5,"train":{"attempts":3,"hits":3},"fight":{"attempts":1,"hits":0},"best":3}]}}}"#;
    let h = load_history(Some(raw));
    let days = h.practice("a").expect("o combo fica").days();
    assert_eq!(days.len(), 1);
    assert_eq!((days[0].train, days[0].fight, days[0].best), (tally(4, 5), tally(0, 1), 3));
}

#[test]
fn tempo_impossivel_nao_vira_ritmo() {
    let mut h = History::default();
    h.hit("a", &[None, Some(f64::NAN), Some(-20.0), Some(300.0)]);
    h.confirm("a");
    let tempo = h.practice("a").unwrap().tempo(4).expect("confirmado");
    assert_eq!(tempo.gaps, [None, None, None, Some(300.0)]);
    for gap in [f64::NAN, f64::INFINITY, -1.0] {
        h.teach("b", 2, 1, gap);
    }
    assert!(h.practice("b").is_none_or(|p| p.taught(2) == 0));
}
