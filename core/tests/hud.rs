use sf6_core::hud::{HudPrefs, HudShape, MAX_OPACITY, MIN_OPACITY, load_hud, save_hud};

#[test]
fn sem_nada_salvo_e_cartao_opaco() {
    assert_eq!(load_hud(None), HudPrefs { shape: HudShape::Card, opacity: MAX_OPACITY });
    assert_eq!(load_hud(Some("isso não é json")), HudPrefs::default());
}

#[test]
fn salva_e_le_de_volta() {
    let p = HudPrefs { shape: HudShape::Strip, opacity: 85 };
    let raw = save_hud(&p);
    assert_eq!(raw, r#"{"shape":"strip","opacity":85}"#);
    assert_eq!(load_hud(Some(&raw)), p);
}

#[test]
fn opacidade_fica_dentro_da_faixa() {
    assert_eq!(load_hud(Some(r#"{"opacity":10}"#)).opacity, MIN_OPACITY);
    assert_eq!(load_hud(Some(r#"{"opacity":250}"#)).opacity, MAX_OPACITY);
    assert_eq!(save_hud(&HudPrefs { shape: HudShape::Card, opacity: 0 }), r#"{"shape":"card","opacity":75}"#);
}

#[test]
fn campo_faltando_ou_desconhecido_usa_o_padrao() {
    assert_eq!(load_hud(Some(r#"{"shape":"strip"}"#)), HudPrefs { shape: HudShape::Strip, opacity: MAX_OPACITY });
    assert_eq!(load_hud(Some(r#"{"shape":"redondo","opacity":80}"#)), HudPrefs::default());
}

#[test]
fn formato_tem_o_nome_que_o_app_desktop_entende() {
    assert_eq!(HudShape::Card.id(), "card");
    assert_eq!(HudShape::Strip.id(), "strip");
}
