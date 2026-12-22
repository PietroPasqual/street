use sf6_core::hud::{DEFAULT_OPACITY, HudPrefs, HudShape, MAX_OPACITY, MIN_OPACITY, load_hud, save_hud};

const PADRAO: HudPrefs = HudPrefs { shape: HudShape::Card, opacity: DEFAULT_OPACITY, calm: false };

#[test]
fn sem_nada_salvo_e_cartao_quase_solido_com_efeitos() {
    assert_eq!(DEFAULT_OPACITY, 92);
    assert_eq!(load_hud(None), PADRAO);
    assert_eq!(load_hud(Some("isso não é json")), PADRAO);
}

#[test]
fn salva_e_le_de_volta() {
    let p = HudPrefs { shape: HudShape::Strip, opacity: 85, calm: true };
    let raw = save_hud(&p);
    assert_eq!(raw, r#"{"shape":"strip","opacity":85,"calm":true}"#);
    assert_eq!(load_hud(Some(&raw)), p);
}

#[test]
fn preferencia_da_versao_anterior_volta_igual_e_e_salva_igual() {
    let raw = r#"{"shape":"strip","opacity":85}"#;
    let p = load_hud(Some(raw));
    assert_eq!(p, HudPrefs { shape: HudShape::Strip, opacity: 85, calm: false });
    assert_eq!(save_hud(&p), raw);
}

#[test]
fn opacidade_fica_dentro_da_faixa() {
    assert_eq!(load_hud(Some(r#"{"opacity":10}"#)).opacity, MIN_OPACITY);
    assert_eq!(load_hud(Some(r#"{"opacity":250}"#)).opacity, MAX_OPACITY);
    assert_eq!(save_hud(&HudPrefs { opacity: 0, ..PADRAO }), r#"{"shape":"card","opacity":75}"#);
}

#[test]
fn campo_faltando_ou_desconhecido_usa_o_padrao() {
    assert_eq!(load_hud(Some(r#"{"shape":"strip"}"#)), HudPrefs { shape: HudShape::Strip, ..PADRAO });
    assert_eq!(load_hud(Some(r#"{"shape":"redondo","opacity":80}"#)), PADRAO);
}

#[test]
fn formato_tem_o_nome_que_o_app_desktop_entende() {
    assert_eq!(HudShape::Card.id(), "card");
    assert_eq!(HudShape::Strip.id(), "strip");
}
