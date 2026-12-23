use serde_json::{Value, json};
use sf6_core::input::device::Device;
use sf6_core::progress::{
    ControlMode, MAX_FAVORITES, NotationMode, PROGRESS_KEY, Progress, load_progress, save_progress, start_for,
    toggle_favorite, toggle_learned, with_last_character, with_last_combo, with_level,
};
use sf6_core::quiz::Level;

fn default() -> Progress {
    Progress { notation: NotationMode::Arrows, control_mode: ControlMode::Classic, ..Progress::default() }
}
fn p(learned: &[&str], notation: NotationMode, last_character: Option<&str>, last_combo: Option<&str>) -> Progress {
    Progress {
        learned: learned.iter().map(|s| s.to_string()).collect(),
        notation,
        control_mode: ControlMode::Classic,
        last_character: last_character.map(Into::into),
        last_combo: last_combo.map(Into::into),
        ..Progress::default()
    }
}

#[test]
fn chave_do_app() {
    assert_eq!(PROGRESS_KEY, "sf6guia:progress");
}

#[test]
fn usa_o_padrao_quando_nao_ha_nada_salvo() {
    assert_eq!(load_progress(None), default());
}

#[test]
fn usa_o_padrao_com_json_corrompido() {
    assert_eq!(load_progress(Some("{{")), default());
    assert_eq!(load_progress(Some("[]")), default());
    assert_eq!(load_progress(Some("null")), default());
}

#[test]
fn usa_o_padrao_com_campos_de_tipo_errado() {
    assert_eq!(load_progress(Some(r#"{"learned":5,"notation":"x"}"#)), default());
    assert_eq!(load_progress(Some(r#"{"learned":[1],"notation":"arrows"}"#)), default());
    assert_eq!(load_progress(Some(r#"{"learned":[],"notation":"x"}"#)), default());
    assert_eq!(
        load_progress(Some(r#"{"learned":["ryu-a"],"notation":"x"}"#)),
        p(&["ryu-a"], NotationMode::Arrows, None, None)
    );
    assert_eq!(load_progress(Some(r#"{"learned":["ryu-a"]}"#)), p(&["ryu-a"], NotationMode::Arrows, None, None));
}

#[test]
fn le_um_progresso_valido() {
    assert_eq!(
        load_progress(Some(r#"{"learned":["ryu-1"],"notation":"numpad"}"#)),
        p(&["ryu-1"], NotationMode::Numpad, None, None)
    );
}

#[test]
fn grava_no_mesmo_formato_da_versao_antiga() {
    let saved: Value = serde_json::from_str(&save_progress(&p(&["a"], NotationMode::Numpad, None, None))).unwrap();
    assert_eq!(saved, json!({"learned": ["a"], "notation": "numpad"}));
    let saved: Value =
        serde_json::from_str(&save_progress(&p(&[], NotationMode::Arrows, Some("ryu"), Some("ryu-x")))).unwrap();
    assert_eq!(saved, json!({"learned": [], "notation": "arrows", "lastCharacter": "ryu", "lastCombo": "ryu-x"}));
}

#[test]
fn adiciona_e_remove_sem_duplicar() {
    let p1 = toggle_learned(&default(), "ryu-1");
    assert_eq!(p1.learned, ["ryu-1"]);
    assert!(toggle_learned(&p1, "ryu-1").learned.is_empty());
}

#[test]
fn le_last_character_valido() {
    assert_eq!(
        load_progress(Some(r#"{"learned":[],"notation":"arrows","lastCharacter":"ryu"}"#)),
        p(&[], NotationMode::Arrows, Some("ryu"), None)
    );
}

#[test]
fn ignora_last_character_de_tipo_errado_mantendo_o_resto() {
    assert_eq!(
        load_progress(Some(r#"{"learned":["a"],"notation":"numpad","lastCharacter":5}"#)),
        p(&["a"], NotationMode::Numpad, None, None)
    );
    assert_eq!(
        load_progress(Some(r#"{"learned":["a"],"notation":"numpad","lastCharacter":""}"#)),
        p(&["a"], NotationMode::Numpad, None, None)
    );
}

#[test]
fn with_last_character_troca_so_o_ultimo_personagem() {
    assert_eq!(
        with_last_character(&p(&["a"], NotationMode::Numpad, Some("ken"), None), "ryu"),
        p(&["a"], NotationMode::Numpad, Some("ryu"), None)
    );
}

#[test]
fn le_last_combo_valido_junto_com_o_resto() {
    assert_eq!(
        load_progress(Some(r#"{"learned":["a"],"notation":"arrows","lastCharacter":"ryu","lastCombo":"ryu-poke"}"#)),
        p(&["a"], NotationMode::Arrows, Some("ryu"), Some("ryu-poke"))
    );
}

#[test]
fn descarta_so_o_last_combo_estragado() {
    assert_eq!(
        load_progress(Some(r#"{"learned":["a"],"notation":"numpad","lastCombo":["x"]}"#)),
        p(&["a"], NotationMode::Numpad, None, None)
    );
}

#[test]
fn with_last_combo_troca_so_o_ultimo_combo() {
    assert_eq!(
        with_last_combo(&p(&[], NotationMode::Arrows, Some("ken"), None), "ryu-poke"),
        p(&[], NotationMode::Arrows, Some("ken"), Some("ryu-poke"))
    );
}

#[test]
fn progresso_antigo_abre_sem_nivel() {
    let loaded = load_progress(Some(r#"{"learned":["a"],"notation":"arrows"}"#));
    assert_eq!(loaded.level, None);
    assert_eq!(loaded.learned, ["a"]);
}

#[test]
fn le_e_grava_o_nivel() {
    let saved = save_progress(&with_level(&default(), Level::Avancado));
    assert!(saved.contains("\"level\":\"avancado\""), "{saved}");
    assert_eq!(load_progress(Some(&saved)).level, Some(Level::Avancado));
    assert!(!save_progress(&default()).contains("level"));
}

#[test]
fn nivel_estragado_descarta_so_ele() {
    let loaded = load_progress(Some(r#"{"learned":["a"],"notation":"numpad","level":"mestre"}"#));
    assert_eq!(loaded.level, None);
    assert_eq!(loaded.learned, ["a"]);
    assert_eq!(loaded.notation, NotationMode::Numpad);
}

#[test]
fn progresso_novo_herda_a_notacao() {
    let novo = start_for(None, &p(&[], NotationMode::Numpad, None, None));
    assert_eq!(novo.notation, NotationMode::Numpad);
    assert!(novo.learned.is_empty() && novo.level.is_none());
    let salvo = start_for(Some(r#"{"learned":["a"],"notation":"arrows"}"#), &p(&[], NotationMode::Numpad, None, None));
    assert_eq!(salvo.notation, NotationMode::Arrows);
    assert_eq!(salvo.learned, ["a"]);
}

#[test]
fn mains_entram_ate_o_limite_e_saem_ao_desmarcar() {
    let mut p = default();
    for id in ["ryu", "ken", "jp", "luke"] {
        p = toggle_favorite(&p, id);
    }
    assert_eq!(p.favorites, ["ryu", "ken", "jp"]);
    assert_eq!(p.favorites.len(), MAX_FAVORITES);
    p = toggle_favorite(&p, "ken");
    assert_eq!(p.favorites, ["ryu", "jp"]);
    p = toggle_favorite(&p, "luke");
    assert_eq!(p.favorites, ["ryu", "jp", "luke"]);
}

#[test]
fn mains_sao_gravados_e_lidos_e_ausentes_nao_mudam_o_formato() {
    let p = toggle_favorite(&default(), "ryu");
    let saved: Value = serde_json::from_str(&save_progress(&p)).unwrap();
    assert_eq!(saved["favorites"], json!(["ryu"]));
    assert_eq!(load_progress(Some(&save_progress(&p))).favorites, ["ryu"]);
    let sem: Value = serde_json::from_str(&save_progress(&default())).unwrap();
    assert!(sem.get("favorites").is_none());
}

#[test]
fn mains_estragados_descartam_so_eles() {
    let p = load_progress(Some(r#"{"learned":["a"],"notation":"arrows","favorites":"ryu"}"#));
    assert!(p.favorites.is_empty());
    assert_eq!(p.learned, ["a"]);
    let p =
        load_progress(Some(r#"{"learned":[],"notation":"arrows","favorites":["ryu",1,"ryu","","ken","jp","luke"]}"#));
    assert_eq!(p.favorites, ["ryu", "ken", "jp"]);
}

#[test]
fn modo_botoes_e_aparelho_sao_salvos() {
    let com = Progress { notation: NotationMode::Buttons, device: Some(Device::Playstation), ..default() };
    let texto = save_progress(&com);
    assert_eq!(serde_json::from_str::<Value>(&texto).unwrap()["device"], "playstation");
    assert_eq!(load_progress(Some(&texto)), com);
    let estragado = load_progress(Some(r#"{"learned":["a"],"notation":"buttons","device":"dreamcast"}"#));
    assert_eq!((estragado.notation, estragado.device), (NotationMode::Buttons, None));
    assert_eq!(estragado.learned, ["a"]);
}

#[test]
fn o_aparelho_acompanha_a_troca_de_jogo() {
    let antes = Progress { device: Some(Device::Keyboard), ..default() };
    assert_eq!(start_for(None, &antes).device, Some(Device::Keyboard));
    assert_eq!(start_for(Some(r#"{"learned":[]}"#), &antes).device, Some(Device::Keyboard));
    let dele = start_for(Some(r#"{"learned":[],"device":"xbox"}"#), &antes);
    assert_eq!(dele.device, Some(Device::Xbox));
}

#[test]
fn um_combo_aprendido_estragado_nao_leva_os_outros() {
    let got = load_progress(Some(r#"{"learned":["ryu-a",1,null,"ryu-b"],"notation":"numpad"}"#));
    assert_eq!(got, p(&["ryu-a", "ryu-b"], NotationMode::Numpad, None, None));
}
