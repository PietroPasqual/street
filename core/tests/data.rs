use std::collections::HashSet;

use sf6_core::data::{all_combos, characters, control_types, devices, get_character, glossary, slug};
use sf6_core::notation::tokenize;

const LAUNCH: [&str; 18] = [
    "ryu", "ken", "chun-li", "guile", "luke", "jamie", "kimberly", "juri", "manon", "marisa", "jp", "zangief",
    "dee-jay", "cammy", "lily", "e-honda", "blanka", "dhalsim",
];

#[test]
fn contem_os_18_personagens_de_lancamento() {
    let ids: Vec<&str> = characters().iter().map(|c| c.id.as_str()).collect();
    for id in LAUNCH {
        assert!(ids.contains(&id), "{id}");
    }
}

#[test]
fn tem_ids_unicos() {
    let ids: HashSet<&str> = characters().iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids.len(), characters().len());
}

#[test]
fn todo_personagem_tem_patch_resumo_e_ao_menos_um_especial() {
    for c in characters() {
        assert!(!c.patch.is_empty(), "{}", c.id);
        assert!(!c.summary.is_empty(), "{}", c.id);
        assert!(!c.specials.is_empty(), "{}", c.id);
        assert!(!c.game_plan.is_empty(), "{}", c.id);
    }
}

#[test]
fn get_character_encontra_por_id() {
    assert_eq!(get_character("ryu").map(|c| c.name.as_str()), Some("Ryu"));
    assert!(get_character("nao-existe").is_none());
}

#[test]
fn combos_tem_ids_unicos_no_app_inteiro() {
    let ids: HashSet<&str> = all_combos().iter().map(|c| c.combo.id.as_str()).collect();
    assert_eq!(ids.len(), all_combos().len());
    assert!(all_combos().len() >= 59);
}

#[test]
fn combos_apontam_para_personagens_existentes() {
    for c in all_combos() {
        assert!(get_character(&c.character_id).is_some(), "{}", c.combo.id);
    }
}

#[test]
fn combos_tem_comando_legivel_e_dica() {
    for c in all_combos() {
        assert!(!tokenize(&c.combo.input).is_empty(), "{}", c.combo.id);
        assert!(!c.combo.tip.is_empty(), "{}", c.combo.id);
    }
}

#[test]
fn todos_os_comandos_de_especiais_e_golpes_chave_sao_legiveis() {
    for ch in characters() {
        for m in ch.specials.iter().chain(ch.key_moves.iter()) {
            assert!(!tokenize(&m.input).is_empty(), "{}: {}", ch.id, m.name);
        }
    }
}

// Os ids salvos no progresso vêm do nome do combo: mudar a regra apagaria o progresso de quem já usa o app.
#[test]
fn ids_de_combo_vem_do_personagem_e_do_nome() {
    for ch in characters() {
        for combo in &ch.combos {
            assert_eq!(combo.id, format!("{}-{}", ch.id, slug(&combo.name)));
        }
    }
}

#[test]
fn slug_gera_ids_legiveis() {
    assert_eq!(slug("Confirmação leve"), "confirmacao-leve");
    assert_eq!(slug("  Canto com OD Tatsu!  "), "canto-com-od-tatsu");
    assert_eq!(slug("Punição (média)"), "punicao-media");
}

#[test]
fn cobre_teclado_controle_e_hitbox() {
    let ids: Vec<&str> = devices().iter().map(|d| d.id.as_str()).collect();
    assert_eq!(ids, ["teclado", "controle", "hitbox"]);
}

#[test]
fn cada_guia_tem_layout_ajustes_e_dicas() {
    for d in devices() {
        assert!(!d.layout.is_empty(), "{}", d.id);
        assert!(!d.settings.is_empty(), "{}", d.id);
        assert!(!d.tips.is_empty(), "{}", d.id);
    }
}

#[test]
fn explica_os_tipos_de_controle_e_a_notacao() {
    assert_eq!(control_types().len(), 2);
    assert!(!glossary().is_empty());
}

#[test]
fn a_busca_ignora_acento_ponto_espaco_e_hifen() {
    use sf6_core::data::normalize;
    assert_eq!(normalize("E. Honda"), "ehonda");
    assert_eq!(normalize("Dee Jay"), "deejay");
    assert_eq!(normalize("Chun-Li"), "chunli");
    assert_eq!(normalize("Ágil Zoneador"), "agilzoneador");
}
