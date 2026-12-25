use sf6_core::data::{Resource, content_for};
use sf6_core::games::GAMES;
use sf6_core::own_combos::{MAX_FILE_BYTES, MAX_OWN, OwnCombo, OwnCombos, check_command, is_own};

fn combo(name: &str, input: &str) -> OwnCombo {
    OwnCombo {
        game: "sf6".into(),
        fighter: "ryu".into(),
        name: name.into(),
        input: input.into(),
        difficulty: 2,
        ..OwnCombo::default()
    }
}

fn file(combos: &str) -> String {
    format!(r#"{{"app":"hit-confirm","type":"combos","version":1,"combos":{combos}}}"#)
}

#[test]
fn todo_combo_do_app_passa_na_validacao() {
    for g in &GAMES {
        for row in content_for(g.id).all_combos() {
            check_command(g.id, &row.combo.input, false, 400).unwrap_or_else(|e| panic!("{}: {e}", row.combo.id));
            if let Some(m) = &row.combo.modern_input {
                check_command(g.id, m, true, 400).unwrap_or_else(|e| panic!("{}: {e}", row.combo.id));
            }
        }
    }
}

#[test]
fn comando_errado_diz_o_que_nao_reconheceu() {
    let why = |input: &str, modern| check_command("sf6", input, modern, 160).unwrap_err();
    assert!(why("2MK > 236XP", false).contains("“X"), "{}", why("2MK > 236XP", false));
    assert!(why("2MK > <img src=x>", false).contains("Não reconheço"));
    // botão do Clássico não entra na versão do Moderno, nem o contrário
    assert!(why("5HP > 236P", true).contains("Moderno"));
    assert!(why("5H > SP", false).contains("Clássico"));
    assert!(why("2MK >", false).contains("Falta um golpe"));
    assert!(why("2MK > , 236P", false).contains("Falta um golpe"));
    assert!(why("", false).contains("Escreva"));
    assert!(why(&"5LP, ".repeat(60), false).contains("160"));
    // em minúsculas também vale
    assert_eq!(check_command("sf6", "j.hp, 2mk > 236hp", false, 160).unwrap(), "j.HP, 2MK > 236HP");
    assert!(check_command("tekken8", "df+2, 1", false, 160).is_ok());
    assert!(check_command("tekken8", "1", true, 160).is_err());
    assert!(check_command("mk1", "1", false, 160).is_err());
}

#[test]
fn guarda_edita_e_apaga() {
    let mut own = OwnCombos::load(None);
    let id = own.put(combo("Minha rota!", "  2MK  >  236HP ")).unwrap();
    assert_eq!(id, "meu-sf6-ryu-minha-rota");
    assert!(is_own(&id));
    let (who, c) = own.find("sf6", &id).unwrap();
    assert_eq!((who, c.input.as_str(), c.difficulty), ("ryu", "2MK > 236HP", 2));
    assert!(own.find("ggst", &id).is_none());
    // a mesma rota com outro nome não entra duas vezes; outra rota com o mesmo nome ganha outro id
    assert!(own.put(combo("Outra", "2MK>236HP")).unwrap_err().contains("Minha rota!"));
    assert_eq!(own.put(combo("Minha rota!", "5HP > 236HP")).unwrap(), "meu-sf6-ryu-minha-rota-2");
    let edited = OwnCombo { name: "Rota nova".into(), ..own.get(&id).unwrap().clone() };
    assert_eq!(own.put(edited).unwrap(), id);
    assert_eq!(own.of("sf6", "ryu").iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Rota nova", "Minha rota!"]);
    assert_eq!(OwnCombos::load(Some(&own.save())), own);
    own.remove(&id);
    assert_eq!(own.len(), 1);
}

#[test]
fn campos_obrigatorios_e_recurso() {
    let mut own = OwnCombos::default();
    assert!(own.put(combo(" ", "5HP")).is_err());
    assert!(own.put(combo("x", "DR")).unwrap_err().contains("botão"));
    assert!(own.put(OwnCombo { fighter: "ninguem".into(), ..combo("x", "5HP") }).is_err());
    assert!(own.put(OwnCombo { difficulty: 9, ..combo("x", "5HP") }).is_err());
    assert!(own.put(OwnCombo { modern: Some("5HP".into()), ..combo("x", "5HP") }).is_err());
    let resource = |input: &str| {
        let mut own = OwnCombos::default();
        let id = own.put(combo("x", input)).unwrap();
        own.find("sf6", &id).unwrap().1.resource
    };
    assert_eq!(resource("5HP > 236HP"), Resource::Nenhum);
    assert_eq!(resource("5HP > DRC, 5HP"), Resource::Drive);
    assert_eq!(resource("5HP > 236PP > SA3"), Resource::Super);
}

#[test]
fn o_arquivo_vai_e_volta() {
    let mut own = OwnCombos::default();
    own.put(OwnCombo { modern: Some("5H > 6SP".into()), tip: "No canto".into(), ..combo("Rota", "5HP > 623HP") })
        .unwrap();
    own.put(OwnCombo { fighter: "ken".into(), ..combo("Do Ken", "5HP > 623HP") }).unwrap();
    let text = own.export("sf6", "ryu");
    assert!(!text.contains("Do Ken") && !text.contains("meu-"));
    let mut other = OwnCombos::default();
    let got = other.import(&text).unwrap();
    assert_eq!((got.added.len(), got.repeated, got.refused.len()), (1, 0, 0));
    assert_eq!(other.of("sf6", "ryu")[0].tip, "No canto");
    // de novo: nada muda
    let again = other.import(&text).unwrap();
    assert_eq!((again.added.len(), again.repeated), (0, 1));
    assert_eq!(other.len(), 1);
}

#[test]
fn importar_so_aceita_o_que_confere() {
    let mut own = OwnCombos::default();
    let ok = r#"{"id":"ryu-roubado","game":"sf6","fighter":"ryu","name":"<b>Oi</b>\u202e","input":"5HP > 623HP","difficulty":1,"x":1}"#;
    let bad = r#"{"game":"sf6","fighter":"ryu","name":"Ruim","input":"<script>","difficulty":1}"#;
    let got = own.import(&file(&format!("[{ok},{bad},{{}},7]"))).unwrap();
    // o id do arquivo não vale, e o nome fica como texto
    assert_eq!(got.added[0].id, "meu-sf6-ryu-b-oi-b");
    assert_eq!(got.added[0].name, "<b>Oi</b>");
    assert_eq!(got.refused.len(), 3);
    assert!(got.refused[0].starts_with("“Ruim”: Não reconheço"), "{}", got.refused[0]);
    assert!(got.refused[1].starts_with("Combo 3: "));
    for text in ["", "[]", "{}", r#"{"app":"hit-confirm","data":{}}"#, &file("[]"), &file("{}")] {
        assert!(own.import(text).is_err(), "{text}");
    }
    assert!(own.import(&file("[]").replace("\"version\":1", "\"version\":2")).unwrap_err().contains("mais nova"));
    assert!(own.import(&" ".repeat(MAX_FILE_BYTES + 1)).unwrap_err().contains("64 KB"));
    assert!(own.import(&file(&format!("[{}]", vec!["1"; 101].join(",")))).unwrap_err().contains("101"));
    assert_eq!(own.len(), 1);
}

#[test]
fn tem_teto_e_descarta_registro_estragado() {
    let mut own = OwnCombos::default();
    let buttons = ["LP", "MP", "HP", "LK", "MK", "HK"];
    for i in 0..MAX_OWN {
        let route: Vec<&str> = (0..4).map(|k| buttons[i / 6usize.pow(k) % 6]).collect();
        own.put(combo(&format!("c{i}"), &route.join(", "))).unwrap();
    }
    assert!(own.put(combo("mais um", "236HP")).unwrap_err().contains("200"));
    let raw = r#"{"combos":[{"id":"ryu-x","game":"sf6","fighter":"ryu","name":"a","input":"5HP","difficulty":1},
        {"id":"meu-a","game":"sf6","fighter":"ryu","name":"a","input":"5HP","difficulty":1},
        {"id":"meu-a","game":"sf6","fighter":"ryu","name":"b","input":"5MP","difficulty":1},
        {"id":"meu-\"]","game":"sf6","fighter":"ryu","name":"c","input":"5MP","difficulty":1}]}"#;
    assert_eq!(OwnCombos::load(Some(raw)).len(), 1);
}

#[test]
fn o_teto_de_golpes_vale_em_todo_jogo() {
    // sem sinal entre eles, o comando passava pela conta de separadores
    for (game, fighter, one) in [
        ("sf6", "ryu", "5MP"),
        ("ggst", "sol", "5K"),
        ("tekken8", "asuka", "df+2"),
        ("gbvsr", "gran", "2M"),
        ("2xko", "ahri", "2M"),
        ("bbcf", "ragna", "2B"),
    ] {
        let long = OwnCombo { game: game.into(), fighter: fighter.into(), ..combo("Longo", &[one; 31].join(" ")) };
        let e = OwnCombos::default().put(long).unwrap_err();
        assert!(e.contains("30 golpes"), "{game}: {e}");
    }
}
