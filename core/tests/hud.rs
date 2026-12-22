use sf6_core::hud::{
    DEFAULT_OPACITY, HudPrefs, MAX_OPACITY, MIN_OPACITY, Mode, Monitor, Place, load_hud, place, save_hud,
};

fn at(x: i32, y: i32) -> Option<Place> {
    Some(Place { x, y })
}
const FULL_HD: Monitor = Monitor { x: 0, y: 0, width: 1920, height: 1080, scale: 1.0 };
/// Um 4K à esquerda do principal, com 150% de escala.
const LEFT_4K: Monitor = Monitor { x: -3840, y: 0, width: 3840, height: 2160, scale: 1.5 };

#[test]
fn sem_nada_salvo_ou_com_valor_estragado_vira_o_padrao() {
    for raw in [None, Some("não é json"), Some("[]"), Some(r#"{"opacity":"muito"}"#)] {
        assert_eq!(load_hud(raw), HudPrefs::default());
    }
    assert_eq!((HudPrefs::default().mode, HudPrefs::default().opacity), (Mode::Train, DEFAULT_OPACITY));
}

#[test]
fn guarda_e_le_de_volta() {
    let p = HudPrefs {
        mode: Mode::Fight,
        opacity: 85,
        calm: true,
        monogram: true,
        train_at: at(10, 20),
        fight_at: at(-300, 5),
    };
    assert_eq!(load_hud(Some(&save_hud(&p))), p);
    assert_eq!(save_hud(&HudPrefs { opacity: 0, ..HudPrefs::default() }), r#"{"mode":"train","opacity":75}"#);
}

#[test]
fn preferencia_do_cartao_e_da_faixa_continua_valendo() {
    let p = load_hud(Some(r#"{"shape":"strip","opacity":85,"calm":true}"#));
    assert_eq!(p, HudPrefs { opacity: 85, calm: true, ..HudPrefs::default() });
}

#[test]
fn opacidade_fica_dentro_da_faixa() {
    assert_eq!(load_hud(Some(r#"{"opacity":5}"#)).opacity, MIN_OPACITY);
    assert_eq!(load_hud(Some(r#"{"opacity":255}"#)).opacity, MAX_OPACITY);
}

#[test]
fn cada_modo_tem_o_proprio_tamanho_e_o_proprio_lugar() {
    assert_eq!((Mode::Train.size(), Mode::Fight.size()), ((560, 110), (220, 36)));
    let p = HudPrefs::default().moved(Mode::Fight, Place { x: 7, y: 8 });
    assert_eq!((p.place(Mode::Train), p.place(Mode::Fight)), (None, at(7, 8)));
    assert_eq!((Mode::Train.id(), Mode::Fight.id(), Mode::Train.other()), ("train", "fight", Mode::Fight));
}

#[test]
fn a_primeira_vez_abre_no_pe_da_tela_no_meio() {
    // 1080 - 110 - 4% de 1080
    assert_eq!(place(None, Mode::Train, &[FULL_HD], 0), at(680, 927));
    assert_eq!(place(None, Mode::Fight, &[LEFT_4K, FULL_HD], 1), at(850, 1001));
}

#[test]
fn volta_para_onde_ficou_e_para_dentro_se_sobrar_para_fora() {
    assert_eq!(place(at(100, 50), Mode::Train, &[FULL_HD], 0), at(100, 50));
    assert_eq!(place(at(1600, 1010), Mode::Train, &[FULL_HD], 0), at(1360, 970));
    // no monitor com escala a janela ocupa mais pixels
    assert_eq!(place(at(-3000, 40), Mode::Train, &[LEFT_4K, FULL_HD], 1), at(-3000, 40));
    assert_eq!(place(at(-700, 40), Mode::Train, &[LEFT_4K, FULL_HD], 1), at(-840, 40));
}

#[test]
fn monitor_desligado_devolve_a_janela_para_o_atual() {
    assert_eq!(place(at(-3000, 40), Mode::Fight, &[FULL_HD], 0), at(850, 1001));
    assert_eq!(place(at(5, 5), Mode::Fight, &[], 0), None);
}
