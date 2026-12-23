use std::collections::BTreeSet;

use serde_json::{Value, json};
use sf6_core::input::bindings::{
    BINDINGS_KEY, Binding, CONTROLS, PadSnapshot, binding_label, binding_owners, controls_for_key, default_bindings,
    describe_pad_change, diff_controls, key_codes, key_controls, load_bindings, merge_pads, pad_capture, pad_controls,
    save_bindings, set_binding,
};
use sf6_core::input::types::{Control, InputEvent};

fn key(code: &str) -> Binding {
    Binding::Key { code: code.into() }
}
fn pad(pressed: &[usize], axes: &[f64], len: usize) -> PadSnapshot {
    PadSnapshot { buttons: (0..len).map(|i| pressed.contains(&i)).collect(), axes: axes.to_vec() }
}
fn set(c: &[Control]) -> BTreeSet<Control> {
    c.iter().copied().collect()
}

#[test]
fn chave_do_app() {
    assert_eq!(BINDINGS_KEY, "sf6guia:bindings");
    assert_eq!(CONTROLS.len(), 20);
}

#[test]
fn teclado_padrao_segue_o_guia_do_app() {
    let b = default_bindings();
    assert_eq!(controls_for_key("KeyA", &b), [Control::Left]);
    assert_eq!(controls_for_key("Space", &b), [Control::Up]);
    assert_eq!(controls_for_key("KeyO", &b), [Control::HP]);
    assert!(controls_for_key("KeyZ", &b).is_empty());
}

#[test]
fn usa_o_padrao_quando_o_salvo_esta_corrompido() {
    assert_eq!(load_bindings(Some("{{")), default_bindings());
    assert_eq!(load_bindings(Some(r#"{"LP":[{"kind":"key"}]}"#)), default_bindings());
    assert_eq!(load_bindings(Some(r#"{"LP":[{"kind":"pad","index":1.5}]}"#)), default_bindings());
    assert_eq!(load_bindings(Some(r#"{"LP":[{"kind":"axis","axis":0,"sign":2}]}"#)), default_bindings());
    assert_eq!(load_bindings(Some(r#"{"LP":5}"#)), default_bindings());
    assert_eq!(load_bindings(Some("[]")), default_bindings());
    assert_eq!(load_bindings(None), default_bindings());
}

#[test]
fn salva_e_le_de_volta() {
    let b = set_binding(&default_bindings(), Control::LP, key("KeyZ"));
    assert_eq!(load_bindings(Some(&save_bindings(&b))), b);
}

#[test]
fn le_a_calibracao_salva_pela_versao_anterior() {
    let old = r#"{"up":[{"kind":"key","code":"KeyW"},{"kind":"pad","index":12},{"kind":"axis","axis":1,"sign":-1}],"LP":[{"kind":"key","code":"KeyZ"}],"side":[]}"#;
    let b = load_bindings(Some(old));
    assert_eq!(controls_for_key("KeyW", &b), [Control::Up]);
    assert_eq!(controls_for_key("KeyZ", &b), [Control::LP]);
    assert!(b.get(Control::Side).is_empty());
    assert!(b.get(Control::HP).is_empty());
    let saved: Value = serde_json::from_str(&save_bindings(&b)).unwrap();
    // o que já estava salvo volta igual; só os controles novos entram com o padrão
    for (control, list) in serde_json::from_str::<Value>(old).unwrap().as_object().unwrap() {
        assert_eq!(&saved[control], list);
    }
}

#[test]
fn grava_no_formato_da_versao_anterior() {
    let saved: Value = serde_json::from_str(&save_bindings(&default_bindings())).unwrap();
    assert_eq!(saved["up"][0], json!({"kind": "key", "code": "Space"}));
    assert_eq!(saved["up"][2], json!({"kind": "pad", "index": 12}));
    assert_eq!(saved["up"][3], json!({"kind": "axis", "axis": 1, "sign": -1}));
    assert_eq!(saved["pause"], json!([{"kind": "key", "code": "F4"}]));
}

#[test]
fn calibrar_uma_tecla_troca_so_as_teclas_daquele_controle() {
    let b = set_binding(&default_bindings(), Control::LP, key("KeyZ"));
    assert_eq!(controls_for_key("KeyZ", &b), [Control::LP]);
    assert!(controls_for_key("KeyU", &b).is_empty());
    assert!(b.get(Control::LP).iter().any(|x| matches!(x, Binding::Pad { .. })));
}

#[test]
fn a_mesma_tecla_nao_comanda_dois_controles() {
    let b = set_binding(&default_bindings(), Control::LP, key("KeyO"));
    assert_eq!(controls_for_key("KeyO", &b), [Control::LP]);
}

#[test]
fn lista_as_teclas_mapeadas_para_o_leitor_global() {
    let codes = key_codes(&default_bindings());
    for c in ["KeyA", "KeyU", "Space", "F2"] {
        assert!(codes.iter().any(|x| x == c), "{c}");
    }
}

#[test]
fn sem_gamepad_nao_ha_controles_ativos() {
    assert!(pad_controls(None, &default_bindings()).is_empty());
}

#[test]
fn le_d_pad_e_botoes_no_mapeamento_padrao() {
    assert_eq!(
        pad_controls(Some(&pad(&[13, 15, 5], &[0.0, 0.0], 17)), &default_bindings()),
        set(&[Control::Down, Control::Right, Control::HP])
    );
}

#[test]
fn le_o_analogico_com_zona_morta() {
    assert_eq!(pad_controls(Some(&pad(&[], &[-0.8, 0.2], 17)), &default_bindings()), set(&[Control::Left]));
}

#[test]
fn gera_eventos_de_apertar_e_soltar() {
    let events = diff_controls(&set(&[Control::Down, Control::LP]), &set(&[Control::Down, Control::Right]), 100.0);
    assert_eq!(events.len(), 2);
    assert!(events.contains(&InputEvent { t: 100.0, control: Control::LP, down: false }));
    assert!(events.contains(&InputEvent { t: 100.0, control: Control::Right, down: true }));
}

#[test]
fn nomeia_teclas_e_botoes_de_um_jeito_legivel() {
    assert_eq!(binding_label(&key("KeyW")), "W");
    assert_eq!(binding_label(&key("Digit4")), "4");
    assert_eq!(binding_label(&key("Space")), "Espaço");
    assert_eq!(binding_label(&key("ArrowLeft")), "Seta ←");
    assert_eq!(binding_label(&key("Numpad5")), "Num 5");
    assert_eq!(binding_label(&key("F2")), "F2");
    assert_eq!(binding_label(&Binding::Pad { index: 2 }), "Controle: X/□");
    assert_eq!(binding_label(&Binding::Pad { index: 14 }), "Controle: D-pad ←");
    assert_eq!(binding_label(&Binding::Pad { index: 20 }), "Controle: botão 20");
    assert_eq!(binding_label(&Binding::Axis { axis: 0, sign: -1 }), "Controle: analógico ←");
    assert_eq!(binding_label(&Binding::Axis { axis: 3, sign: 1 }), "Controle: eixo 3+");
}

#[test]
fn acha_o_botao_recem_apertado() {
    assert_eq!(
        pad_capture(Some(&pad(&[], &[0.0, 0.0], 16)), Some(&pad(&[3], &[0.0, 0.0], 16))),
        Some(Binding::Pad { index: 3 })
    );
}

#[test]
fn ignora_botoes_que_ja_estavam_apertados() {
    assert_eq!(pad_capture(Some(&pad(&[3], &[0.0, 0.0], 16)), Some(&pad(&[3], &[0.0, 0.0], 16))), None);
}

#[test]
fn acha_um_eixo_que_passou_da_zona_morta() {
    assert_eq!(
        pad_capture(Some(&pad(&[], &[0.0, 0.0], 16)), Some(&pad(&[], &[0.0, -0.9], 16))),
        Some(Binding::Axis { axis: 1, sign: -1 })
    );
    assert_eq!(pad_capture(Some(&pad(&[], &[0.0, -0.9], 16)), Some(&pad(&[], &[0.0, -0.9], 16))), None);
}

#[test]
fn sem_controle_nada() {
    assert_eq!(pad_capture(None, None), None);
}

#[test]
fn lado_e_pausa_nao_usam_botoes_do_controle() {
    let b = default_bindings();
    for c in [Control::Side, Control::Pause] {
        assert!(b.get(c).iter().all(|x| matches!(x, Binding::Key { .. })));
    }
}

#[test]
fn sem_controle_nao_ha_leitura() {
    assert_eq!(merge_pads(&[]), None);
}

#[test]
fn soma_os_botoes_e_fica_com_o_eixo_mais_forte() {
    let merged = merge_pads(&[pad(&[], &[-0.2, 0.0], 17), pad(&[2], &[0.9, 0.0], 17)]).unwrap();
    assert!(merged.buttons[2]);
    assert!(!merged.buttons[3]);
    assert_eq!(merged.axes[0], 0.9);
}

#[test]
fn controles_de_tamanhos_diferentes_somam_ate_o_maior() {
    let small = PadSnapshot { buttons: vec![true], axes: vec![] };
    let merged = merge_pads(&[small, pad(&[16], &[0.0, -1.0], 17)]).unwrap();
    assert_eq!(merged.buttons.len(), 17);
    assert!(merged.buttons[0] && merged.buttons[16]);
    assert_eq!(merged.axes, [0.0, -1.0]);
}

#[test]
fn donos_de_uma_tecla_sao_os_outros_controles_que_a_usam() {
    let b = default_bindings();
    assert_eq!(binding_owners(&b, &key("KeyS"), Control::HP), [Control::Down]);
    // o próprio controle não conta como conflito
    assert!(binding_owners(&b, &key("KeyS"), Control::Down).is_empty());
    assert!(binding_owners(&b, &key("KeyQ"), Control::HP).is_empty());
    // depois de trocar, a tecla só tem um dono
    let next = set_binding(&b, Control::HP, key("KeyS"));
    assert!(binding_owners(&next, &key("KeyS"), Control::HP).is_empty());
}

#[test]
fn monitor_diz_se_veio_do_dpad_ou_do_analogico() {
    let parado = pad(&[], &[0.0, 0.0, 0.0, 0.0], 17);
    assert_eq!(describe_pad_change(Some(&parado), &pad(&[13], &[0.0; 4], 17)).as_deref(), Some("botão 13 (D-pad ↓)"));
    assert_eq!(describe_pad_change(Some(&parado), &pad(&[2], &[0.0; 4], 17)).as_deref(), Some("botão 2 (X/□)"));
    assert_eq!(
        describe_pad_change(Some(&parado), &pad(&[], &[-0.98, 0.0, 0.0, 0.0], 17)).as_deref(),
        Some("eixo 0: -0.98 (analógico)")
    );
    // segurar não repete; só o que acabou de acontecer
    let segurando = pad(&[13], &[0.0; 4], 17);
    assert_eq!(describe_pad_change(Some(&segurando), &segurando), None);
    assert_eq!(describe_pad_change(None, &pad(&[20], &[], 21)).as_deref(), Some("botão 20"));
}

#[test]
fn um_controle_estragado_nao_apaga_os_outros() {
    let raw = r#"{"LP":[{"kind":"key","code":"KeyQ"}],"MP":"invalido"}"#;
    let b = load_bindings(Some(raw));
    assert_eq!(b.get(Control::LP), [Binding::Key { code: "KeyQ".into() }]);
    assert_eq!(b.get(Control::MP), default_bindings().get(Control::MP));
}

#[test]
fn duas_teclas_do_mesmo_controle_so_soltam_juntas() {
    let b = default_bindings();
    let codes = ["Space".to_owned(), "KeyW".to_owned()];
    assert_eq!(key_controls(&codes, &b), set(&[Control::Up]));
    assert_eq!(key_controls(&codes[1..], &b), set(&[Control::Up]));
    assert!(key_controls(&codes[..0], &b).is_empty());
}

#[test]
fn o_analogico_divide_o_circulo_em_oito_fatias_iguais() {
    let b = default_bindings();
    let at = |deg: f64| {
        let (y, x) = deg.to_radians().sin_cos();
        pad_controls(Some(&pad(&[], &[x, y], 17)), &b)
    };
    assert_eq!(at(20.0), set(&[Control::Right]));
    assert_eq!(at(25.0), set(&[Control::Right, Control::Down]));
    assert_eq!(at(65.0), set(&[Control::Right, Control::Down]));
    assert_eq!(at(70.0), set(&[Control::Down]));
}

#[test]
fn a_zona_morta_escolhida_decide_quando_a_direcao_conta() {
    use sf6_core::input::deadzone::{DEADZONE_DEFAULT, apply_deadzone};
    let b = default_bindings();
    let read = |mut axes: Vec<f64>, zone| {
        apply_deadzone(&mut axes, zone);
        pad_controls(Some(&pad(&[], &axes, 17)), &b)
    };
    // sem nenhum limite escondido por cima do ajuste
    assert_eq!(read(vec![0.2, 0.0], 0.15), set(&[Control::Right]));
    assert_eq!(read(vec![0.2, 0.2], 0.15), set(&[Control::Right, Control::Down]));
    assert!(read(vec![0.1, 0.0], 0.15).is_empty());
    assert!(read(vec![0.6, 0.0], 0.7).is_empty());
    // quem nunca mexeu no ajuste continua com a metade do curso
    assert!(read(vec![0.45, 0.0], DEADZONE_DEFAULT).is_empty());
    assert_eq!(read(vec![0.55, 0.0], DEADZONE_DEFAULT), set(&[Control::Right]));
    // o direcional que chega como eixo 9 não é alavanca: o ajuste não vale para ele
    let hat = set_binding(&b, Control::Right, Binding::Axis { axis: 9, sign: 1 });
    let at = |v: f64| pad_controls(Some(&pad(&[], &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, v], 17)), &hat);
    assert!(at(0.3).is_empty());
    assert_eq!(at(1.0), set(&[Control::Right]));
}

#[test]
fn o_monitor_mostra_a_alavanca_assim_que_ela_conta() {
    let still = pad(&[], &[0.0, 0.0], 17);
    let light = pad(&[], &[0.3, 0.02], 17);
    assert_eq!(describe_pad_change(Some(&still), &light).as_deref(), Some("eixo 0: +0.30 (analógico)"));
    // o tremor do outro eixo não é direção
    assert_eq!(describe_pad_change(Some(&pad(&[], &[0.3, 0.0], 17)), &light), None);
}

#[test]
fn calibracao_antiga_ganha_os_controles_novos_sem_perder_teclas() {
    // salva por uma versão sem Parry, Impact e os atalhos novos; F6 e o LB já faziam outra coisa
    let raw = r#"{"LP":[{"kind":"key","code":"F6"},{"kind":"pad","index":4}],"side":[{"kind":"key","code":"F2"}]}"#;
    let b = load_bindings(Some(raw));
    assert_eq!(b.get(Control::LP).len(), 2);
    assert!(b.get(Control::Mode).is_empty(), "F6 continua sendo o LP");
    assert_eq!(b.get(Control::Impact), [key("KeyY")]);
    assert_eq!(b.get(Control::Hide), [key("F7")]);
    assert_eq!(b.get(Control::Next), [key("F8")]);
    assert_eq!(b.get(Control::Reset), [key("F9")]);
    assert_eq!(b.get(Control::Confirm), [key("F10")]);
    assert_eq!(b.get(Control::Rhythm), [key("F3")]);
    // quem apagou um atalho novo de propósito não o recebe de volta
    let cleared = load_bindings(Some(&save_bindings(&set_binding(&b, Control::HP, key("F7")))));
    assert!(cleared.get(Control::Hide).is_empty());
}

#[test]
fn atalhos_do_app_nao_tem_botao_de_controle_por_padrao() {
    let b = default_bindings();
    for c in [Control::Mode, Control::Hide, Control::Next, Control::Reset, Control::Confirm, Control::Rhythm] {
        assert!(b.get(c).iter().all(|x| matches!(x, Binding::Key { .. })), "{c:?}");
    }
}

#[test]
fn parry_e_impact_apertam_dois_botoes_de_uma_vez() {
    use sf6_core::input::recorder::Recorder;
    use sf6_core::input::types::Button;
    let mut r = Recorder::new(true);
    r.feed(&InputEvent { t: 0.0, control: Control::Parry, down: true });
    r.feed(&InputEvent { t: 500.0, control: Control::Impact, down: true });
    let presses: Vec<_> = r.entries().iter().map(|e| e.press.clone()).collect();
    assert_eq!(presses, [vec![Button::MP, Button::MK], vec![Button::HP, Button::HK]]);
}

/// Pelo manual da Capcom: LB/L1 é o Drive Impact (HP+HK) e LT/L2 é o Drive Parry (MP+MK).
#[test]
fn calibracao_salva_com_parry_e_impact_trocados_e_corrigida_uma_vez() {
    let pad = |index| Binding::Pad { index };
    let b = default_bindings();
    assert!(b.get(Control::Impact).contains(&pad(4)) && b.get(Control::Parry).contains(&pad(6)));

    let antiga = r#"{"LP":[{"kind":"key","code":"KeyM"}],"parry":[{"kind":"key","code":"KeyH"},{"kind":"pad","index":4}],"impact":[{"kind":"key","code":"KeyY"},{"kind":"pad","index":6}]}"#;
    let b = load_bindings(Some(antiga));
    assert_eq!(b.get(Control::Parry), [key("KeyH"), pad(6)]);
    assert_eq!(b.get(Control::Impact), [key("KeyY"), pad(4)]);
    assert_eq!(b.get(Control::LP), [key("KeyM")]);

    // quem escolhe Parry no LB e Impact no LT daqui em diante fica com a escolha
    let escolhida = set_binding(&set_binding(&b, Control::Parry, pad(4)), Control::Impact, pad(6));
    assert_eq!(load_bindings(Some(&save_bindings(&escolhida))), escolhida);
}

#[test]
fn a_alavanca_vem_inteira_de_um_controle_so() {
    // o maior de cada eixo, somado de dois controles, dava uma diagonal que ninguém fez
    let merged = merge_pads(&[pad(&[], &[0.9, 0.1], 17), pad(&[], &[-0.2, 0.6], 17)]).unwrap();
    assert_eq!(merged.axes, [0.9, 0.1]);
    // cada alavanca é escolhida sozinha, e os eixos depois delas não formam par
    let axes = |a: [f64; 6]| pad(&[], &a, 17);
    let merged = merge_pads(&[axes([0.9, 0.1, 0.0, 0.1, 1.0, 0.0]), axes([0.0, 0.0, 0.5, 0.5, 0.0, -1.0])]).unwrap();
    assert_eq!(merged.axes, [0.9, 0.1, 0.5, 0.5, 1.0, -1.0]);
}
