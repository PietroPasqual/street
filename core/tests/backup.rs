use sf6_core::backup::{HUD_KEY, backup_keys, make_backup, read_backup};
use sf6_core::diary::DIARY_KEY;
use sf6_core::games::GAME_KEY;
use sf6_core::history::HISTORY_KEY;
use sf6_core::input::bindings::{BINDINGS_KEY, default_bindings, save_bindings};

#[test]
fn chaves_cobrem_jogo_progresso_de_cada_jogo_calibracao_e_janela() {
    let keys = backup_keys();
    for k in [
        GAME_KEY,
        "sf6guia:progress",
        "hitconfirm:progress:ggst",
        "hitconfirm:progress:gbvsr",
        "hitconfirm:progress:2xko",
        "hitconfirm:progress:bbcf",
        BINDINGS_KEY,
        HUD_KEY,
        HISTORY_KEY,
        DIARY_KEY,
    ] {
        assert!(keys.contains(&k), "{k}");
    }
    assert!(!keys.contains(&""));
}

#[test]
fn vai_e_volta_sem_perder_nada() {
    let progress = r#"{"learned":["ryu-a","ryu-b"],"notation":"numpad"}"#.to_owned();
    let bindings = save_bindings(&default_bindings());
    let history = r#"{"combos":{"ryu-a":{"days":[{"day":20809,"train":{"attempts":3,"hits":2}}]}}}"#;
    let text = make_backup(
        &[
            (GAME_KEY, Some("ggst".into())),
            ("sf6guia:progress", Some(progress.clone())),
            ("hitconfirm:progress:ggst", None),
            (HISTORY_KEY, Some(history.into())),
            (BINDINGS_KEY, Some(bindings.clone())),
        ],
        "2026-12-17T12:00:00Z",
    );
    // o progresso fica legível no arquivo, como objeto
    assert!(text.contains("\"learned\""));
    let b = read_backup(&text).unwrap();
    assert_eq!(b.exported_at.as_deref(), Some("2026-12-17T12:00:00Z"));
    let get = |k: &str| b.entries.iter().find(|(key, _)| *key == k).map(|(_, v)| v.clone());
    assert_eq!(get(GAME_KEY).as_deref(), Some("ggst"));
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&get("sf6guia:progress").unwrap()).unwrap(),
        serde_json::from_str::<serde_json::Value>(&progress).unwrap()
    );
    assert_eq!(get("hitconfirm:progress:ggst"), None);
    assert!(get(BINDINGS_KEY).is_some());
    assert_eq!(
        b.summary(),
        [
            "Jogo escolhido: Guilty Gear -Strive-",
            "Street Fighter 6: 2 combos aprendidos",
            "Histórico de treino: 1 combo",
            "Calibração de teclas e botões: Street Fighter 6"
        ]
    );
}

#[test]
fn recusa_arquivos_que_nao_sao_backup_ou_estao_estragados() {
    assert!(read_backup("oi").unwrap_err().contains("não é um backup"));
    assert!(read_backup(r#"{"app":"outro","version":1,"data":{}}"#).unwrap_err().contains("não é um backup"));
    assert!(read_backup(r#"{"app":"hit-confirm","version":9,"data":{}}"#).unwrap_err().contains("mais nova"));
    assert!(read_backup(r#"{"app":"hit-confirm","version":1,"data":{}}"#).unwrap_err().contains("vazio"));
    let jogo_ruim = r#"{"app":"hit-confirm","version":1,"data":{"hitconfirm:jogo":"tekken"}}"#;
    assert!(read_backup(jogo_ruim).unwrap_err().contains("estragado"));
    let progresso_ruim = r#"{"app":"hit-confirm","version":1,"data":{"sf6guia:progress":[1,2]}}"#;
    assert!(read_backup(progresso_ruim).unwrap_err().contains("estragado"));
    // chave desconhecida é ignorada, não importada
    let extra = r#"{"app":"hit-confirm","version":1,"data":{"hitconfirm:jogo":"sf6","outra":"x"}}"#;
    assert_eq!(read_backup(extra).unwrap().entries, [(GAME_KEY, "sf6".to_owned())]);
}

#[test]
fn a_regra_de_cima_e_baixo_vai_e_volta_no_backup() {
    let text = make_backup(&[("hitconfirm:socd", Some("up".into()))], "2026-12-22");
    let back = read_backup(&text).expect("o app gravou esse arquivo");
    assert_eq!(back.entries, vec![("hitconfirm:socd", "up".to_owned())]);
    assert!(back.summary().iter().any(|line| line.contains("Cima e baixo")), "{:?}", back.summary());
    assert!(read_backup(&text.replace("\"up\"", "\"qualquer\"")).is_err());
}

#[test]
fn o_diario_das_lutas_vai_no_backup() {
    let diary = r#"{"notes":[{"day":20809,"combo":"ryu-a","attempts":3,"hits":2}]}"#;
    let back = read_backup(&make_backup(&[(DIARY_KEY, Some(diary.into()))], "2026-12-22")).unwrap();
    assert_eq!(back.summary(), ["Diário: 1 luta"]);
}
