use std::collections::{HashMap, HashSet};

use sf6_core::data::{
    Character, GlossaryItem, Situation, all_combos, characters, content_for, control_types, devices, get_character,
    glossary, situation_label, slug,
};
use sf6_core::games::GAMES;
use sf6_core::input::combo::parse_combo;
use sf6_core::notation::{BBCF, GBVSR, GGST, SF6, TEKKEN, TokenKind, XKO, tokenize, tokenize_with};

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

fn ggst() -> &'static sf6_core::data::Content {
    content_for("ggst")
}

#[test]
fn cada_jogo_tem_seu_conteudo() {
    assert!(ggst().get_character("sol").is_some());
    assert!(ggst().get_character("ryu").is_none());
    assert!(content_for("sf6").get_character("sol").is_none());
    assert_eq!(content_for("sf6").characters().len(), 32);
    assert_eq!(content_for("sf6").all_combos().len(), all_combos().len());
}

#[test]
fn combos_do_strive_usam_recursos_do_strive() {
    let allowed = GAMES[2].resources;
    for c in ggst().all_combos() {
        assert!(allowed.contains(&c.combo.resource), "{}: {:?}", c.combo.id, c.combo.resource);
    }
}

#[test]
fn comandos_do_strive_sao_legiveis() {
    let n = GAMES[2].notation;
    for ch in ggst().characters() {
        let inputs = ch.combos.iter().map(|c| (c.id.as_str(), c.input.as_str())).chain(
            ch.specials.iter().chain(&ch.supers).chain(&ch.key_moves).map(|m| (m.name.as_str(), m.input.as_str())),
        );
        for (what, input) in inputs {
            let tokens = tokenize_with(input, n);
            assert!(!tokens.is_empty(), "{}: {what}", ch.id);
            for t in tokens {
                let loose =
                    t.kind == TokenKind::Text && t.value.len() == 1 && t.value.chars().all(|c| c.is_ascii_uppercase());
                assert!(!loose, "{}: {what}: letra solta {:?} em {input:?}", ch.id, t.value);
            }
        }
    }
}

#[test]
fn ids_de_combo_do_strive_sao_unicos_e_vem_do_lutador() {
    let ids: HashSet<&str> = ggst().all_combos().iter().map(|c| c.combo.id.as_str()).collect();
    assert_eq!(ids.len(), ggst().all_combos().len());
    for ch in ggst().characters() {
        assert!(!ch.combos.is_empty(), "{} sem combos", ch.id);
        assert!(ch.combos.iter().any(|c| c.difficulty == 1), "{} sem combo fácil", ch.id);
        for c in &ch.combos {
            assert_eq!(c.id, format!("{}-{}", ch.id, slug(&c.name)));
        }
    }
}

#[test]
fn guia_do_strive() {
    assert_eq!(ggst().devices().len(), 3);
    assert_eq!(ggst().control_types().len(), 2);
    assert_eq!(ggst().control_types()[0].name, "Clássico");
    assert_eq!(ggst().control_types()[1].name, "NEXUS");
    assert!(ggst().glossary().iter().any(|g| g.term.contains("RC")));
    assert!(ggst().glossary().iter().any(|g| g.term.contains("NEXUS")));
    for d in ggst().devices() {
        assert!(!d.layout.is_empty() && !d.settings.is_empty() && !d.tips.is_empty(), "{}", d.id);
    }
}

#[test]
fn todo_combo_tem_versao_classica_e_moderna() {
    let pendentes: Vec<&str> = include_str!("modern-pendentes.txt")
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    for game_id in ["sf6", "ggst"] {
        let g = GAMES.iter().find(|x| x.id == game_id).unwrap();
        assert!(g.has_modern, "{game_id}");
        for c in content_for(game_id).all_combos() {
            let m = c.combo.modern_input.as_deref().unwrap_or("");
            let key = format!("{game_id}:{}", c.combo.id);
            let pendente = pendentes.iter().any(|p| *p == key);
            if m.is_empty() {
                // ou falta golpe nesse controle, ou a wiki ainda não diz o comando
                assert!(pendente != !c.combo.modern_missing.is_empty(), "{key} sem modern_input e sem motivo");
                for golpe in &c.combo.modern_missing {
                    assert!(c.combo.input.contains(golpe.as_str()), "{key}: {golpe} não está no combo");
                }
                continue;
            }
            assert!(c.combo.modern_missing.is_empty(), "{key} tem versão e diz que não tem");
            assert!(!pendente, "{key} já tem modern_input: tire da lista de pendentes");
            assert!(!tokenize_with(m, g.modern_notation).is_empty(), "{game_id}: {} modern inválido", c.combo.id);
        }
    }
}

#[test]
fn elenco_completo_do_strive() {
    let ggst = content_for("ggst");
    let mut ids: Vec<&str> = ggst.characters().iter().map(|c| c.id.as_str()).collect();
    ids.sort_unstable();
    let mut expected: Vec<&str> = "sol ky may axl chipp potemkin faust millia zato ramlethal leo nagoriyuki giovanna \
         anji ino goldlewis jacko happy-chaos baiken testament bridget sin bedman asuka johnny elphelt aba slayer \
         dizzy venom unika lucy jam robo-ky ragna"
        .split_whitespace()
        .collect();
    expected.sort_unstable();
    assert_eq!(ids, expected);
    assert!(ggst.all_combos().len() >= 70);
}

fn assert_glossario(game: usize) {
    let g = &GAMES[game];
    let content = content_for(g.id);
    let n = g.notation;
    let terms: Vec<String> = content.glossary().iter().map(|g| g.term.clone()).collect();
    let words: HashSet<&str> =
        terms.iter().flat_map(|t| t.split(|c: char| c.is_whitespace() || "/(),".contains(c))).collect();
    let explained = |s: &str| terms.iter().any(|t| t.contains(s));
    // Abreviações em minúsculas (dc, hjc, microdash...) precisam aparecer no glossário como palavra inteira.
    let glossary_words: HashSet<String> = content
        .glossary()
        .iter()
        .flat_map(|g| [g.term.as_str(), g.meaning.as_str()])
        .flat_map(|s| s.split(|c: char| !c.is_alphanumeric()))
        .map(str::to_lowercase)
        .collect();
    let mut missing = Vec::new();
    for ch in content.characters() {
        let inputs = ch
            .combos
            .iter()
            .map(|c| c.input.as_str())
            .chain(ch.specials.iter().chain(&ch.supers).chain(&ch.key_moves).map(|m| m.input.as_str()));
        for input in inputs {
            if input.contains('[') && !explained("[") {
                missing.push(format!("[ ] em {input:?}"));
            }
            for t in tokenize_with(input, n) {
                let ok = match t.kind {
                    TokenKind::Sep => explained(t.value.trim()),
                    TokenKind::Text if t.value.chars().any(|c| c.is_ascii_uppercase()) => {
                        words.contains(t.value.trim())
                    }
                    TokenKind::Text => t
                        .value
                        .split(|c: char| !c.is_ascii_alphabetic())
                        .filter(|w| w.len() > 1)
                        .all(|w| glossary_words.contains(w)),
                    _ => true,
                };
                if !ok {
                    missing.push(format!("{:?} em {input:?}", t.value));
                }
            }
        }
    }
    missing.sort();
    missing.dedup_by(|a, b| a.split(" em ").next() == b.split(" em ").next());
    assert!(missing.is_empty(), "{}: sem explicação no glossário: {missing:?}", g.id);
}

#[test]
fn glossario_do_strive_explica_a_notacao_usada() {
    assert_glossario(2);
}

#[test]
fn glossario_do_sf6_explica_a_notacao_usada() {
    assert_glossario(0);
}

/// Lutadores cuja wiki não tem combos difíceis suficientes: (id, mínimo de difíceis).
/// O que falta foi completado com o nível mais alto que a wiki oferece.
const POUCOS_DIFICEIS: &[(&str, usize)] = &[
    // A SuperCombo só marca um combo da Manon como Hard.
    ("manon", 1),
    // Nem a do Dee Jay: as rotas longas de canto estão marcadas como Medium.
    ("dee-jay", 0),
    // A página do Dhalsim só tem confirmações leves e extensões do OD Yoga Flame.
    ("dhalsim", 0),
    // A da A.K.I. tem um único combo Hard.
    ("aki", 1),
    // A página do Alex tem só oito combos, o mais difícil marcado como Intermediate.
    ("alex", 0),
    // O único combo Hard da Asuka depende de feitiços sorteados.
    ("asuka", 0),
    // A página da Queen Dizzy não marca nenhum combo como Hard.
    ("dizzy", 0),
    // Granblue: nestas páginas a wiki marca um combo Hard, ou nenhum.
    ("lancelot", 0),
    ("metera", 1),
    ("charlotta", 1),
    ("ferry", 0),
    ("zooey", 0),
    ("belial", 0),
    ("lucilius", 1),
    ("sandalphon", 1),
    ("wilnas", 1),
    // A do Beelzebub só tem duas rotas escritas; as outras vêm da descrição dos golpes.
    ("beelzebub", 1),
    // 2XKO: a wiki não marca rota Hard nestas páginas, ou marca uma.
    ("akali", 0),
    ("caitlyn", 0),
    ("lux", 0),
    ("sett", 0),
    ("warwick", 0),
    ("yasuo", 0),
    ("jinx", 1),
    ("samira", 1),
    ("teemo", 1),
    // BlazBlue: a página do Terumi não marca nada como Hard; a da Litchi, um combo só.
    ("terumi", 0),
    ("litchi", 1),
    // A página do Kunimitsu na Wavu tem um único combo de lançamento.
    ("kunimitsu", 1),
];

/// Lutadores do BlazBlue com um só combo que a wiki marca como fácil.
const POUCOS_FACEIS: &[&str] = &["taokaka", "izanami"];

/// Escada: ao menos 2 combos de cada dificuldade, no máximo 12, todos com situação e "quando usar".
fn assert_escada(ch: &Character) {
    let hard_min = POUCOS_DIFICEIS.iter().find(|(id, _)| *id == ch.id).map_or(2, |&(_, n)| n);
    for d in 1..=3u8 {
        let n = ch.combos.iter().filter(|c| c.difficulty == d).count();
        // a página da Senna quase só tem rotas fáceis e difíceis
        let poucos = d == 2 && ch.id == "senna" || d == 1 && POUCOS_FACEIS.contains(&ch.id.as_str());
        let min = if d == 3 { hard_min } else { 2 - usize::from(poucos) };
        assert!(n >= min, "{}: só {n} combo(s) de dificuldade {d}", ch.id);
    }
    assert!(ch.combos.len() >= 6, "{}: só {} combos", ch.id, ch.combos.len());
    assert!(ch.combos.len() <= 12, "{}: {} combos", ch.id, ch.combos.len());
    for c in &ch.combos {
        assert!(c.situation.is_some(), "{}: sem situação", c.id);
        let when = c.when.as_deref().unwrap_or("");
        assert!(!when.is_empty() && when.chars().count() <= 120, "{}: quando usar {:?}", c.id, when);
    }
}

#[test]
fn escada_completa_do_sf6() {
    let content = content_for("sf6");
    assert_eq!(content.characters().len(), 32);
    for ch in content.characters() {
        assert_escada(ch);
    }
}

#[test]
fn situacao_em_todo_combo_do_sf6() {
    for ch in content_for("sf6").characters() {
        for c in &ch.combos {
            assert!(c.situation.is_some(), "{}: sem situação", c.id);
            assert!(c.when.as_deref().is_some_and(|w| !w.trim().is_empty()), "{}: sem quando usar", c.id);
            if c.position.as_deref() == Some("canto") {
                assert_eq!(c.situation, Some(Situation::Canto), "{}: combo só de canto", c.id);
            }
        }
    }
}

#[test]
fn escada_completa_do_strive() {
    let content = content_for("ggst");
    assert_eq!(content.characters().len(), 35);
    for ch in content.characters() {
        assert_escada(ch);
    }
}

#[test]
fn situacao_em_todo_combo_do_strive() {
    for ch in content_for("ggst").characters() {
        for c in &ch.combos {
            assert!(c.situation.is_some(), "{}: sem situação", c.id);
            assert!(c.when.as_deref().is_some_and(|w| !w.trim().is_empty()), "{}: sem quando usar", c.id);
            if c.position.as_deref() == Some("canto") {
                assert_eq!(c.situation, Some(Situation::Canto), "{}: combo só de canto", c.id);
            }
        }
    }
}

#[test]
fn treino_do_sf6_julga_todo_combo() {
    for c in content_for("sf6").all_combos() {
        assert!(parse_combo(&c.combo.input).iter().any(|s| s.verifiable), "{}: nada verificável", c.combo.id);
    }
}

#[test]
fn ids_atuais_continuam() {
    let ids: HashSet<String> =
        ["sf6", "ggst"].iter().flat_map(|g| content_for(g).all_combos().iter().map(|c| c.combo.id.clone())).collect();
    for id in include_str!("fixtures/combo-ids-2026-12-17.txt").lines() {
        assert!(ids.contains(id), "combo sumiu: {id}");
    }
}

#[test]
fn situacoes_tem_id_e_rotulo() {
    assert_eq!(Situation::ALL.len(), 7);
    assert_eq!(Situation::from_id("parede"), Some(Situation::Parede));
    assert_eq!(Situation::from_id("anti_aereo"), Some(Situation::AntiAereo));
    assert_eq!(situation_label(Situation::Counter), "Counter Hit");
    assert_eq!(situation_label(Situation::Pulo), "Pulando");
    let ryu = content_for("sf6").get_character("ryu").unwrap();
    assert!(ryu.combos.iter().all(|c| c.situation.is_some() && c.when.as_deref().is_some_and(|w| !w.is_empty())));
}

fn tekken() -> &'static sf6_core::data::Content {
    content_for("tekken8")
}

#[test]
fn elenco_completo_do_tekken() {
    let mut ids: Vec<&str> = tekken().characters().iter().map(|c| c.id.as_str()).collect();
    ids.sort_unstable();
    let mut expected: Vec<&str> =
        "alisa anna armor-king asuka azucena bob bryan claudio clive devil-jin dragunov eddy \
         fahkumram feng heihachi hwoarang jack-8 jin jun kazuya king kuma kunimitsu lars law lee leo leroy lidia lili \
         miary-zo nina panda paul raven reina roger-jr shaheen steve victor xiaoyu yoshimitsu zafina"
            .split_whitespace()
            .collect();
    expected.sort_unstable();
    assert_eq!(ids, expected);
    assert!(tekken().all_combos().len() >= 250);
}

#[test]
fn escada_completa_do_tekken() {
    for ch in tekken().characters() {
        assert_escada(ch);
        assert!(!ch.specials.is_empty() && !ch.key_moves.is_empty(), "{}: sem golpes", ch.id);
        assert!(ch.patch.starts_with("Wavu "), "{}: {}", ch.id, ch.patch);
    }
}

#[test]
fn combos_do_tekken_usam_recursos_e_situacoes_do_tekken() {
    let g = &GAMES[1];
    assert_eq!(g.id, "tekken8");
    for c in tekken().all_combos() {
        assert!(g.resources.contains(&c.combo.resource), "{}: {:?}", c.combo.id, c.combo.resource);
        let sit = c.combo.situation.expect("situação");
        assert!(g.situations.contains(&sit), "{}: {sit:?}", c.combo.id);
        let heat = c
            .combo
            .input
            .split(|ch: char| ch.is_whitespace() || ch == ',' || ch == '>')
            .any(|p| p.starts_with("H.") || p == "2+3" || p == "HB!");
        assert_eq!(heat, c.combo.resource == sf6_core::data::Resource::Heat, "{}: Heat", c.combo.id);
    }
}

#[test]
fn comandos_do_tekken_sao_legiveis() {
    let n = GAMES[1].notation;
    for ch in tekken().characters() {
        let inputs = ch.combos.iter().map(|c| (c.id.as_str(), c.input.as_str())).chain(
            ch.specials.iter().chain(&ch.supers).chain(&ch.key_moves).map(|m| (m.name.as_str(), m.input.as_str())),
        );
        for (what, input) in inputs {
            let tokens = tokenize_with(input, n);
            assert!(!tokens.is_empty(), "{}: {what}", ch.id);
            for t in tokens {
                let loose = t.kind == TokenKind::Text && t.value.len() == 1;
                assert!(!loose, "{}: {what}: caractere solto {:?} em {input:?}", ch.id, t.value);
            }
        }
    }
}

#[test]
fn ids_de_combo_do_tekken_sao_unicos_e_vem_do_lutador() {
    let ids: HashSet<&str> = tekken().all_combos().iter().map(|c| c.combo.id.as_str()).collect();
    assert_eq!(ids.len(), tekken().all_combos().len());
    for ch in tekken().characters() {
        for c in &ch.combos {
            assert_eq!(c.id, format!("{}-{}", ch.id, slug(&c.name)));
        }
    }
}

#[test]
fn guia_do_tekken() {
    assert_eq!(tekken().devices().len(), 3);
    assert!(tekken().control_types().is_empty());
    for t in ["T!", "H.", "CH", "ws"] {
        assert!(tekken().glossary().iter().any(|g| g.term.split_whitespace().any(|w| w == t)), "glossário sem {t}");
    }
    for d in tekken().devices() {
        assert!(!d.layout.is_empty() && !d.settings.is_empty() && !d.tips.is_empty(), "{}", d.id);
    }
}

#[test]
fn glossario_do_tekken_explica_a_notacao_usada() {
    assert_glossario(1);
}

fn granblue() -> &'static sf6_core::data::Content {
    content_for("gbvsr")
}

#[test]
fn elenco_completo_do_granblue() {
    let mut ids: Vec<&str> = granblue().characters().iter().map(|c| c.id.as_str()).collect();
    ids.sort_unstable();
    let mut expected: Vec<&str> =
        "2b anila anre avatar-belial beatrix beelzebub belial cagliostro charlotta djeeta djeeta-ex eustace ferry \
         galleon gran gran-ex grimnir id ilsa katalina ladiva lancelot lowain lucilius meg metera narmaya narmaya-ex \
         nier percival sandalphon seox siegfried soriz vane vaseraga versusia vikala vira wilnas yuel zeta zooey"
            .split_whitespace()
            .collect();
    expected.sort_unstable();
    assert_eq!(ids, expected);
    assert!(granblue().all_combos().len() >= 400);
}

#[test]
fn escada_completa_do_granblue() {
    for ch in granblue().characters() {
        assert_escada(ch);
        assert!(!ch.specials.is_empty() && !ch.supers.is_empty() && !ch.key_moves.is_empty(), "{}: sem golpes", ch.id);
        assert_eq!(ch.game_plan.len(), 4, "{}", ch.id);
        assert!(ch.patch.starts_with("Dustloop"), "{}: {}", ch.id, ch.patch);
    }
}

#[test]
fn combos_do_granblue_usam_recursos_e_situacoes_do_granblue() {
    let g = &GAMES[3];
    for c in granblue().all_combos() {
        // o recurso escrito é o que o comando gasta
        assert_eq!(c.combo.resource, sf6_core::input::granblue::resource(&c.combo.input), "{}", c.combo.id);
        assert!(g.resources.contains(&c.combo.resource), "{}", c.combo.id);
        let canto = c.combo.position.as_deref() == Some("canto");
        assert_eq!(canto, c.combo.situation == Some(Situation::Canto), "{}: canto", c.combo.id);
    }
}

#[test]
fn comandos_do_granblue_sao_legiveis() {
    let n = GAMES[3].notation;
    for ch in granblue().characters() {
        let inputs = ch.combos.iter().map(|c| (c.id.as_str(), c.input.as_str())).chain(
            ch.specials.iter().chain(&ch.supers).chain(&ch.key_moves).map(|m| (m.name.as_str(), m.input.as_str())),
        );
        for (what, input) in inputs {
            let tokens = tokenize_with(input, n);
            assert!(!tokens.is_empty(), "{}: {what}", ch.id);
            for t in tokens {
                let loose =
                    t.kind == TokenKind::Text && t.value.len() == 1 && t.value.chars().all(|c| c.is_ascii_uppercase());
                assert!(!loose, "{}: {what}: letra solta {:?} em {input:?}", ch.id, t.value);
            }
        }
    }
}

#[test]
fn ids_de_combo_do_granblue_sao_unicos_e_vem_do_lutador() {
    let ids: HashSet<&str> = granblue().all_combos().iter().map(|c| c.combo.id.as_str()).collect();
    assert_eq!(ids.len(), granblue().all_combos().len());
    for ch in granblue().characters() {
        for c in &ch.combos {
            assert_eq!(c.id, format!("{}-{}", ch.id, slug(&c.name)));
        }
    }
}

#[test]
fn guia_do_granblue() {
    assert_eq!(granblue().devices().len(), 3);
    assert!(granblue().control_types().is_empty());
    for d in granblue().devices() {
        assert!(!d.layout.is_empty() && !d.settings.is_empty() && !d.tips.is_empty(), "{}", d.id);
    }
}

#[test]
fn glossario_do_granblue_explica_a_notacao_usada() {
    assert_glossario(3);
}

fn xko() -> &'static sf6_core::data::Content {
    content_for("2xko")
}

#[test]
fn elenco_completo_do_xko() {
    let mut ids: Vec<&str> = xko().characters().iter().map(|c| c.id.as_str()).collect();
    ids.sort_unstable();
    let expected: Vec<&str> =
        "ahri akali blitzcrank braum caitlyn darius ekko illaoi jinx lux samira senna sett teemo thresh vi warwick yasuo"
            .split_whitespace()
            .collect();
    assert_eq!(ids, expected);
    assert!(xko().all_combos().len() >= 190);
}

#[test]
fn escada_completa_do_xko() {
    for ch in xko().characters() {
        assert_escada(ch);
        assert!(!ch.specials.is_empty() && !ch.supers.is_empty() && !ch.key_moves.is_empty(), "{}: sem golpes", ch.id);
        assert_eq!(ch.game_plan.len(), 4, "{}", ch.id);
        assert!(ch.patch.starts_with("2XKO Wiki, página de "), "{}: {}", ch.id, ch.patch);
    }
}

#[test]
fn combos_do_2xko_usam_recursos_e_situacoes_do_xko() {
    let g = &GAMES[4];
    for c in xko().all_combos() {
        // o recurso escrito é o que o comando gasta
        assert_eq!(c.combo.resource, sf6_core::input::xko::resource(&c.combo.input), "{}", c.combo.id);
        assert!(g.resources.contains(&c.combo.resource), "{}", c.combo.id);
        // só os combos do próprio campeão: nada de assistência nem troca
        assert!(!c.combo.input.contains('T') || c.combo.input.contains("Throw") || c.combo.input.contains("OTG"));
        let canto = c.combo.position.as_deref() == Some("canto");
        assert_eq!(canto, c.combo.situation == Some(Situation::Canto), "{}: canto", c.combo.id);
    }
}

#[test]
fn comandos_do_2xko_sao_legiveis() {
    let n = GAMES[4].notation;
    for ch in xko().characters() {
        let inputs = ch.combos.iter().map(|c| (c.id.as_str(), c.input.as_str())).chain(
            ch.specials.iter().chain(&ch.supers).chain(&ch.key_moves).map(|m| (m.name.as_str(), m.input.as_str())),
        );
        for (what, input) in inputs {
            let tokens = tokenize_with(input, n);
            assert!(!tokens.is_empty(), "{}: {what}", ch.id);
            for t in tokens {
                let loose =
                    t.kind == TokenKind::Text && t.value.len() == 1 && t.value.chars().all(|c| c.is_ascii_uppercase());
                assert!(!loose, "{}: {what}: letra solta {:?} em {input:?}", ch.id, t.value);
            }
        }
    }
}

#[test]
fn ids_de_combo_do_2xko_sao_unicos_e_vem_do_lutador() {
    let ids: HashSet<&str> = xko().all_combos().iter().map(|c| c.combo.id.as_str()).collect();
    assert_eq!(ids.len(), xko().all_combos().len());
    for ch in xko().characters() {
        for c in &ch.combos {
            assert_eq!(c.id, format!("{}-{}", ch.id, slug(&c.name)));
        }
    }
}

#[test]
fn guia_do_xko() {
    assert_eq!(xko().devices().len(), 3);
    assert!(xko().control_types().is_empty());
    for d in xko().devices() {
        assert!(!d.layout.is_empty() && !d.settings.is_empty() && !d.tips.is_empty(), "{}", d.id);
    }
}

#[test]
fn glossario_do_2xko_explica_a_notacao_usada() {
    assert_glossario(4);
}

fn blazblue() -> &'static sf6_core::data::Content {
    content_for("bbcf")
}

#[test]
fn elenco_completo_do_blazblue() {
    let mut ids: Vec<&str> = blazblue().characters().iter().map(|c| c.id.as_str()).collect();
    ids.sort_unstable();
    let expected: Vec<&str> =
        "amane arakune azrael bang bullet carl celica es hakumen hazama hibiki izanami izayoi jin jubei kagura \
         kokonoe lambda litchi mai makoto mu naoto nine noel nu platinum rachel ragna relius susanoo tager taokaka \
         terumi tsubaki valkenhayn"
            .split_whitespace()
            .collect();
    assert_eq!(ids, expected);
    assert!(blazblue().all_combos().len() >= 320);
}

#[test]
fn escada_completa_do_blazblue() {
    for ch in blazblue().characters() {
        assert_escada(ch);
        assert!(!ch.specials.is_empty() && !ch.supers.is_empty() && !ch.key_moves.is_empty(), "{}: sem golpes", ch.id);
        assert_eq!(ch.game_plan.len(), 4, "{}", ch.id);
        assert!(ch.patch.starts_with("Dustloop, página de "), "{}: {}", ch.id, ch.patch);
    }
}

#[test]
fn combos_do_blazblue_usam_recursos_e_situacoes_do_blazblue() {
    let g = &GAMES[5];
    for c in blazblue().all_combos() {
        // o recurso escrito é o que o comando gasta: cada lutador tem os seus Distortion Drives
        let fighter = blazblue().get_character(&c.character_id);
        let spent = sf6_core::input::blazblue::resource(fighter, &c.combo.input);
        assert_eq!(c.combo.resource, spent, "{}", c.combo.id);
        assert!(g.resources.contains(&c.combo.resource), "{}", c.combo.id);
        let canto = c.combo.position.as_deref() == Some("canto");
        assert_eq!(canto, c.combo.situation == Some(Situation::Canto), "{}: canto", c.combo.id);
    }
}

#[test]
fn comandos_do_blazblue_sao_legiveis() {
    let n = GAMES[5].notation;
    for ch in blazblue().characters() {
        let inputs = ch.combos.iter().map(|c| (c.id.as_str(), c.input.as_str())).chain(
            ch.specials.iter().chain(&ch.supers).chain(&ch.key_moves).map(|m| (m.name.as_str(), m.input.as_str())),
        );
        for (what, input) in inputs {
            let tokens = tokenize_with(input, n);
            assert!(!tokens.is_empty(), "{}: {what}", ch.id);
            for t in tokens {
                let loose =
                    t.kind == TokenKind::Text && t.value.len() == 1 && t.value.chars().all(|c| c.is_ascii_uppercase());
                assert!(!loose, "{}: {what}: letra solta {:?} em {input:?}", ch.id, t.value);
            }
        }
    }
}

#[test]
fn ids_de_combo_do_blazblue_sao_unicos_e_vem_do_lutador() {
    let ids: HashSet<&str> = blazblue().all_combos().iter().map(|c| c.combo.id.as_str()).collect();
    assert_eq!(ids.len(), blazblue().all_combos().len());
    for ch in blazblue().characters() {
        for c in &ch.combos {
            assert_eq!(c.id, format!("{}-{}", ch.id, slug(&c.name)));
        }
    }
}

#[test]
fn guia_do_blazblue() {
    assert_eq!(blazblue().devices().len(), 3);
    assert!(blazblue().control_types().is_empty());
    for d in blazblue().devices() {
        assert!(!d.layout.is_empty() && !d.settings.is_empty() && !d.tips.is_empty(), "{}", d.id);
    }
}

#[test]
fn glossario_do_blazblue_explica_a_notacao_usada() {
    assert_glossario(5);
}

#[test]
fn cada_jogo_fala_das_proximas_atualizacoes() {
    for g in &GAMES {
        let up = content_for(g.id).upcoming();
        assert!(!up.checked.is_empty(), "{}", g.id);
        assert!(up.items.len() >= 2, "{}", g.id);
        for item in &up.items {
            assert!(!item.title.is_empty() && !item.when.is_empty() && !item.text.is_empty(), "{}", g.id);
        }
        assert!(up.note.contains("combo"), "{}: o aviso precisa dizer que os combos podem mudar", g.id);
    }
}

#[test]
fn controle_mostra_os_botoes_do_xbox_e_do_playstation() {
    for g in &GAMES {
        let content = content_for(g.id);
        let pad = content.devices().iter().find(|d| d.id == "controle").expect("guia do controle");
        assert!(pad.layout_title.as_deref().is_some_and(|t| t.starts_with("Botões padrão")), "{}", g.id);
        for face in ["X / □", "Y / △", "A / ✕", "B / ○"] {
            assert!(pad.layout.iter().any(|k| k.key == face), "{}: falta {face}", g.id);
        }
    }
}

#[test]
fn o_glossario_explica_uma_palavra_da_notacao() {
    let sf6 = content_for("sf6");
    assert!(sf6.explain("SA2").unwrap().starts_with("Super Arts"));
    assert!(sf6.explain("DRC").unwrap().starts_with("Drive Rush Cancel"));
    assert!(sf6.explain("dl.").unwrap().starts_with("Atrasar"));
    assert_eq!(sf6.explain("inexistente"), None);
    assert!(ggst().explain("dl.").unwrap().contains("dl. = atrasar"));
    assert!(ggst().explain("RRC").unwrap().starts_with("Roman Cancel"));
    assert!(tekken().explain("T!").unwrap().contains("Tornado"));
    assert!(tekken().explain("ZEN.").unwrap().contains("Zenshin"));
}

#[test]
fn a_legenda_de_um_combo_traz_so_as_siglas_dele_na_ordem() {
    let terms = |items: Vec<&GlossaryItem>| items.iter().map(|g| g.term.clone()).collect::<Vec<_>>();
    let sf6 = content_for("sf6");
    let input = "PC 5HP > DRC, dl. 5HP > SA3, DRC";
    assert_eq!(terms(sf6.explained_in([input], &SF6)), ["CH / PC", "DRC", "dl.", "SA1 / SA2 / SA3"]);
    assert!(sf6.explained_in(["5LP, 5LP"], &SF6).is_empty());

    // no Tekken, das posturas só entram as do lutador
    let jin = tekken().get_character("jin").unwrap();
    let inputs = jin.combos.iter().map(|c| c.input.as_str()).chain(jin.key_moves.iter().map(|m| m.input.as_str()));
    let own: Vec<_> = tekken().explained_in(inputs, &TEKKEN).into_iter().filter(|g| g.is_stance()).collect();
    assert!(own.iter().any(|g| g.term.starts_with("ZEN")), "{own:?}");
    assert!(own.iter().all(|g| g.meaning.contains("Jin")), "{own:?}");
    assert!(tekken().glossary().iter().filter(|g| g.is_stance()).count() > 60);
}

#[test]
fn cada_jogo_explica_os_sinais_de_ligacao_no_glossario() {
    for (game, notation) in
        [("sf6", &SF6), ("tekken8", &TEKKEN), ("ggst", &GGST), ("gbvsr", &GBVSR), ("2xko", &XKO), ("bbcf", &BBCF)]
    {
        let links = content_for(game).glossary().iter().filter(|g| g.is_link()).map(|g| g.term.as_str());
        let text = links.collect::<Vec<_>>().join(" ");
        for sign in notation.link_signs() {
            assert!(text.contains(sign), "{game} não explica {sign}: {text}");
        }
    }
}

/// Os botões do Clássico não aparecem na versão simplificada: `LP`, `236P`, `5K`, `c.S`...
#[test]
fn versao_simplificada_nao_tem_botao_do_classico() {
    for g in GAMES.iter().filter(|g| g.has_modern) {
        for c in content_for(g.id).all_combos() {
            let Some(m) = &c.combo.modern_input else { continue };
            for t in tokenize_with(m, g.modern_notation).iter().filter(|t| t.kind == TokenKind::Text) {
                let word = t.value.as_str();
                let classic = g.notation.buttons.contains(&word)
                    || (word.len() > 1 && word.chars().all(|x| "LMHPKS".contains(x)))
                    || ["P", "K", "S"].contains(&word);
                assert!(!classic, "{}: \"{m}\" tem o botão {word}", c.combo.id);
            }
        }
    }
}

#[test]
fn sem_versao_no_controle_o_combo_diz_por_que_e_fica_no_classico() {
    use sf6_core::progress::ControlMode::{Classic, Modern};
    let find = |game: &str, id: &str| {
        content_for(game).all_combos().iter().find(|c| c.combo.id == id).map(|c| &c.combo).unwrap()
    };
    let com = find("sf6", "ryu-6hk-com-tatsumaki");
    assert_eq!((com.input_for(Modern), com.is_modern_in(Modern), com.is_modern_in(Classic)), ("6H > SP", true, false));
    assert_eq!(com.modern_gap("Moderno"), None);
    let sem = characters().iter().flat_map(|c| &c.combos).filter(|c| !c.modern_missing.is_empty()).collect::<Vec<_>>();
    assert_eq!(sem.len(), 54);
    for c in &sem {
        assert_eq!(c.input_for(Modern), c.input);
        assert!(!c.is_modern_in(Modern));
        assert!(c.modern_gap("Moderno").unwrap().starts_with("Só sai no Clássico: o Moderno não tem o "));
    }
    let dois = sem.iter().find(|c| c.modern_missing.len() == 2).unwrap();
    assert!(dois.modern_gap("Moderno").unwrap().contains(" nem o "));
    let ggst = content_for("ggst").all_combos().iter().find(|c| c.combo.modern_input.is_none()).unwrap();
    assert!(ggst.combo.modern_gap("NEXUS").unwrap().contains("sem versão NEXUS"));
}

/// Os golpes de um combo escrito, com o sinal que vem antes de cada um.
fn golpes(input: &str) -> Vec<(char, String)> {
    let (mut out, mut sep, mut word) = (vec![], ' ', String::new());
    for ch in input.chars().chain([' ']) {
        if ch == '>' || ch == ',' || ch == '~' || ch == ' ' {
            if !word.is_empty() {
                out.push((sep, std::mem::take(&mut word)));
                sep = ' ';
            }
            if ch != ' ' {
                sep = ch;
            }
        } else {
            word.push(ch);
        }
    }
    out
}

/// O golpe sem o atraso e sem a marca de botão segurado.
fn sem_marcas(golpe: &str) -> String {
    let g = golpe.trim_start_matches("dl.");
    match g.strip_suffix(']').and_then(|g| g.rsplit_once('[')) {
        Some((dir, botao)) if !botao.starts_with(|c: char| c.is_ascii_digit()) => format!("{dir}{botao}"),
        _ => g.to_string(),
    }
}

#[test]
fn a_versao_nexus_segue_a_lista_oficial_de_comandos() {
    let tabela: HashMap<&str, HashMap<&str, &str>> = include_str!("nexus-oficial.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once(' '))
        .map(|(id, l)| (id, l.split(' ').map(|p| p.rsplit_once('=').unwrap()).collect()))
        .collect();
    let mut conferidos = 0;
    for c in content_for("ggst").characters() {
        let oficial = &tabela[c.id.as_str()];
        for combo in &c.combos {
            let Some(nexus) = combo.modern_input.as_deref() else { continue };
            let (classico, nexus) = (golpes(&combo.input), golpes(nexus));
            assert_eq!(classico.len(), nexus.len(), "{}: número de golpes diferente", combo.id);
            let mut antes = String::new();
            for ((sep, golpe), (_, saiu)) in classico.iter().zip(&nexus) {
                let (golpe, saiu) = (sem_marcas(golpe), sem_marcas(saiu));
                let seguida = format!("{antes}~{golpe}");
                antes = if *sep == '~' { seguida.clone() } else { golpe.clone() };
                let esperado = oficial.get(seguida.as_str()).filter(|_| *sep == '~').or(oficial.get(golpe.as_str()));
                if let Some(esperado) = esperado {
                    assert_eq!(saiu, sem_marcas(esperado), "{}: {golpe}", combo.id);
                    conferidos += 1;
                }
                // P, K e S não existem no NEXUS (o S só aparece no SP)
                let sobra = saiu != "WS" && !saiu.ends_with("RC") && saiu.replace("SP", "").contains(['P', 'K', 'S']);
                assert!(!sobra, "{}: sobrou {saiu}", combo.id);
            }
        }
    }
    assert!(conferidos > 600, "só {conferidos} golpes conferidos");
}

#[test]
fn a_versao_moderna_so_usa_golpe_que_existe_no_moderno() {
    let mut conferidos = 0;
    for c in characters() {
        let tabela = sf6_core::moves::fighter(&c.id).unwrap();
        for combo in &c.combos {
            let Some(moderno) = combo.modern_input.as_deref() else { continue };
            let saidas = golpes(moderno);
            for botao in ["LP", "MP", "HP", "LK", "MK", "HK", "PP", "KK"] {
                assert!(!moderno.contains(botao), "{}: sobrou {botao}", combo.id);
            }
            let mut antes = String::new();
            for (_, golpe) in golpes(&combo.input) {
                let golpe = sem_marcas(&golpe);
                let seguida = format!("{}~{golpe}", std::mem::replace(&mut antes, golpe.clone()));
                // o Tatsumaki depois do 6HK do Ryu tem comando próprio
                if tabela.moves.iter().any(|m| m.input == seguida) {
                    continue;
                }
                // os leves saem em sequência mesmo sem comando próprio, e os supers do Dhalsim pedem direção depois
                if golpe.len() < 3
                    || ["236236MP", "214214K"].contains(&golpe.as_str())
                    || golpe.ends_with("LP")
                    || golpe.ends_with("LK")
                {
                    continue;
                }
                let mut nomes = tabela.moves.iter().filter(|m| m.input == golpe).peekable();
                if nomes.peek().is_none() {
                    continue;
                }
                let comandos: Vec<String> =
                    nomes.filter(|m| !m.modern.is_empty()).map(|m| sem_marcas(&m.modern)).collect();
                assert!(!comandos.is_empty(), "{}: {golpe} não existe no Moderno", combo.id);
                assert!(
                    saidas.iter().any(|(_, s)| comandos.contains(&sem_marcas(s))),
                    "{}: {golpe} deveria sair com {comandos:?} em {moderno}",
                    combo.id
                );
                conferidos += 1;
            }
        }
    }
    assert!(conferidos > 600, "só {conferidos} golpes conferidos");
}

// valores refeitos com a tabela da versão 2.0510; ver docs/superpowers/specs/2026-12-22-dano-classico-sf6-design.md
#[test]
fn o_dano_do_classico_e_o_do_patch_atual() {
    let content = content_for("sf6");
    let combos = content.all_combos();
    for (id, dano) in [
        ("ryu-poke-com-hadoken", 1060),             // 2MK 500 + 236HP 700 a 80%
        ("ryu-overhead-depois-do-parry", 2000),     // sem Punish Counter
        ("ryu-nivel-3-no-canto", 5403),             // começa no 5HP, não no 2MK
        ("lily-anti-aereo-no-ar-com-condor", 3360), // com o j.PPP no fim
        ("dee-jay-super-2-de-punish-counter", 4130),
        ("zangief-headbutt-em-lariat", 2620),
    ] {
        let combo = combos.iter().find(|c| c.combo.id == id).unwrap_or_else(|| panic!("{id} sumiu"));
        assert_eq!(combo.combo.damage, Some(dano), "{id}");
    }
}

#[test]
fn o_dano_segue_o_controle_escolhido() {
    use sf6_core::progress::ControlMode::{Classic, Modern};
    for (game, nexus) in [("sf6", false), ("ggst", true)] {
        for c in content_for(game).all_combos().iter().map(|c| &c.combo) {
            assert_eq!(c.damage_for(Classic), c.damage, "{}", c.id);
            let (Some(classico), Some(input)) = (c.damage, c.modern_input.as_deref()) else {
                assert_eq!(c.modern_damage, None, "{}", c.id);
                continue;
            };
            let dano = c.modern_damage.unwrap_or_else(|| panic!("{} sem dano no controle simplificado", c.id));
            assert_eq!(c.damage_for(Modern), Some(dano));
            if nexus {
                assert_eq!(dano, (classico * 8 + 5) / 10, "{}", c.id);
            } else if input.contains("SP") {
                // só o golpe com SP perde 20%: o total fica entre 80% e o dano cheio
                assert!(dano <= classico && dano * 100 >= classico * 79, "{}: {classico} e {dano}", c.id);
            } else {
                assert_eq!(dano, classico, "{} não usa SP", c.id);
            }
        }
    }
}
