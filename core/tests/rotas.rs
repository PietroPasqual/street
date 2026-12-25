//! As rotas escritas batem com o jogo de hoje: comandos que existem, Counter Hit marcado e nada que um patch tirou.
//! Fontes em docs/superpowers/specs/2026-12-23-revisao-combos-strive-e-patch-sf6-design.md
use sf6_core::data::{Situation, content_for};
use sf6_core::moves::Field;
use std::collections::{HashMap, HashSet};

/// Os golpes de um combo, cada um com o que veio antes dele numa sequência: `c.S > 236S~8` = `c.S`, `236S`, `236S~8`.
fn golpes(input: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut seguida = false;
    for word in input.replace('~', " ~ ").split([' ', ',', '>']).filter(|w| !w.is_empty()) {
        let golpe = word.trim_start_matches("dl.");
        if golpe == "~" {
            seguida = true;
        } else if !golpe.is_empty() && !["CH", "CL", "AA", "WS", "microdash", "dash"].contains(&golpe) {
            let antes = out.last().filter(|_| seguida).map(|a| format!("{a}~"));
            out.push(format!("{}{golpe}", antes.unwrap_or_default()));
            seguida = false;
        }
    }
    out
}

/// `236[S]` e `[4]6[H]` são o golpe segurado: tira só os colchetes do botão.
fn solto(golpe: &str) -> String {
    let mut out = golpe.to_string();
    for b in ["P", "K", "S", "H", "D"] {
        out = out.replace(&format!("[{b}]"), b);
    }
    out
}

/// Quantas direções vêm antes do primeiro botão.
fn direcoes(golpe: &str) -> usize {
    golpe.trim_start_matches("j.").chars().take_while(|c| !c.is_ascii_uppercase()).filter(char::is_ascii_digit).count()
}

#[test]
fn todo_especial_do_strive_existe_na_lista_oficial() {
    let lista: HashMap<&str, HashSet<&str>> = include_str!("nexus-oficial.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once(' '))
        .map(|(id, l)| (id, l.split(' ').map(|p| p.rsplit_once('=').unwrap().0).collect()))
        .collect();
    let mut fora = vec![];
    let mut conferidos = 0;
    for c in content_for("ggst").characters() {
        for combo in &c.combos {
            for golpe in golpes(&combo.input) {
                let golpe = solto(golpe.rsplit('~').next().unwrap());
                // "665K" é a corrida (66) e o 5K
                let golpe = golpe.strip_prefix("66").filter(|g| g.len() > 1).unwrap_or(&golpe).to_string();
                if direcoes(&golpe) < 2 || golpe.ends_with("RC") || !golpe.contains(|c: char| c.is_ascii_uppercase()) {
                    continue;
                }
                conferidos += 1;
                // a lista não repete o golpe no ar quando ele é o mesmo do chão
                let no_chao = golpe.trim_start_matches("j.");
                let kara =
                    [("nagoriyuki", "632146K"), ("baiken", "236236H")].contains(&(c.id.as_str(), golpe.as_str()));
                if !kara && !lista[c.id.as_str()].contains(golpe.as_str()) && !lista[c.id.as_str()].contains(no_chao) {
                    fora.push(format!("{}: {golpe}", combo.id));
                }
            }
        }
    }
    assert!(conferidos > 400, "só {conferidos} especiais conferidos");
    assert!(fora.is_empty(), "comando que não existe:\n{}", fora.join("\n"));
}

#[test]
fn combo_de_counter_hit_do_strive_diz_ch() {
    let sem: Vec<&str> = content_for("ggst")
        .all_combos()
        .iter()
        .map(|c| &c.combo)
        .filter(|c| {
            c.situation == Some(Situation::Counter)
                || c.name.contains("Counter Hit")
                || c.when.as_deref().is_some_and(|w| w.contains("Counter Hit") && !w.contains(" ou "))
        })
        .filter(|c| !c.input.split(' ').any(|w| w == "CH"))
        .map(|c| c.id.as_str())
        .collect();
    assert!(sem.is_empty(), "sem o CH na rota: {sem:?}");
}

#[test]
fn nenhum_lutador_repete_a_mesma_rota() {
    for jogo in ["sf6", "ggst", "gbvsr", "2xko", "bbcf"] {
        for c in content_for(jogo).characters() {
            let mut vistas = HashSet::new();
            for combo in &c.combos {
                let rota = combo.input.replace(' ', "").trim_start_matches("CH").to_string();
                assert!(vistas.insert(rota), "{}: rota repetida", combo.id);
            }
        }
    }
}

/// O que a versão 2.00 do Strive tirou: Wild Assault, Roman Cancel depois de Overdrive invencível e ligações de alguns
/// lutadores.
#[test]
fn nenhuma_rota_do_strive_usa_o_que_o_patch_tirou() {
    for c in content_for("ggst").characters() {
        for combo in &c.combos {
            let todos = golpes(&combo.input);
            assert!(!todos.iter().any(|g| ["236D", "214D"].contains(&solto(g).as_str())), "{}: Wild Assault", combo.id);
            for par in todos.windows(2) {
                let overdrive = direcoes(&par[0]) >= 6;
                assert!(!(overdrive && par[1].ends_with("RC")), "{}: Roman Cancel depois de {}", combo.id, par[0]);
            }
            let comeco = combo.input.trim_start_matches("CH ");
            let caiu = match c.id.as_str() {
                // o 5H não emenda mais no 214S, e o 6H não levanta quem está no chão
                "leo" => comeco.starts_with("c.S > 5H > 214[S]") || comeco.contains("> 6H > [4]6H"),
                // o 2H não levanta mais quem está no chão
                "anji" => comeco.starts_with("2H"),
                // o 214S~S não quica mais na parede
                "sin" => comeco.contains("214S~S"),
                _ => false,
            };
            assert!(!caiu, "{}: não liga desde a 2.00", combo.id);
        }
    }
}

#[test]
fn a_tela_controles_do_strive_ensina_as_acoes_de_hoje() {
    let guia = content_for("ggst");
    for (id, burst, escudo, blitz) in [
        ("teclado", "L + I ou L + O", "A + L + J ou A + L + U", "D + L"),
        ("controle", "RB + Y ou RB + B / R1 + △ ou R1 + ○", "← + RB + X ou A / ← + R1 + □ ou ✕", "→ + RB / R1"),
    ] {
        let tela = guia.devices().iter().find(|d| d.id == id).unwrap();
        let acoes: Vec<_> = tela.more.iter().flat_map(|m| &m.layout).collect();
        let tecla = |acao: &str| acoes.iter().find(|l| l.action.starts_with(acao)).map(|l| l.key.as_str());
        assert_eq!(tecla("Burst"), Some(burst), "{id}");
        assert_eq!(tecla("Deflect Shield"), Some(escudo), "{id}");
        assert_eq!(tecla("Counter Blitz"), Some(blitz), "{id}");
        assert_eq!(tecla("Wild Assault"), None, "{id}: saiu do jogo na 2.00");
    }
}

fn sf6(id: &str) -> sf6_core::data::Combo {
    content_for("sf6").all_combos().iter().find(|c| c.combo.id == id).unwrap_or_else(|| panic!("{id}")).combo.clone()
}

#[test]
fn o_moderno_do_ken_segue_a_versao_2_0510() {
    let ken = sf6_core::moves::fighter("ken").unwrap();
    for (classico, moderno) in [
        ("5MP", "5M"),
        ("5MP~HP", "5M~M"),
        ("5MK", ""),
        ("2MP", "Auto+M"),
        ("236LP", "1SP"),
        ("236MP", "2SP"),
        ("236HP", "3SP"),
        ("236PP", "Auto+2SP"),
        ("236MK", "SP"),
        ("236KK", "Auto+SP"),
    ] {
        let golpe = ken.moves.iter().find(|m| m.input == classico).unwrap();
        assert_eq!(golpe.modern, moderno, "{classico}");
    }
    assert_eq!(sf6("ken-poke-com-hadoken").modern_input.as_deref(), Some("2M > 3SP"));
    assert_eq!(sf6("ken-jinrai-medio-perto-do-canto").modern_input.as_deref(), Some("5M~M > SP~SP, 623H"));
    let so_classico = sf6("ken-target-combo-do-5mk");
    assert_eq!((so_classico.modern_input, so_classico.modern_missing), (None, vec!["5MK".to_string()]));
}

#[test]
fn o_dano_segue_o_scaling_da_versao_2_0510() {
    assert_eq!(sf6("ryu-punicao-maxima-no-canto").damage, Some(5567)); // o 214PP ganhou 30% de scaling inicial
    assert_eq!(sf6("blanka-2mp-de-longe-com-super-2").damage, Some(3600)); // o 214PP ganhou 20%
}

/// Valores da nota oficial da 2.0510 que a wiki ainda não trocou.
#[test]
fn os_frames_seguem_a_nota_oficial() {
    for (lutador, golpe, acerto, bloqueio) in [
        ("ryu", "5HP", "+4", "-3"),
        ("ryu", "5HK", "+9", "+3"),
        ("ryu", "5HP~HK", "KD +39", "+3"),
        ("chun-li", "4HP", "+5", "+1"),
        ("ed", "2LP", "+4", "-3"),
        ("m-bison", "2HP", "0", "-4"),
        ("dhalsim", "6HPHK", "KD +23", "-6"),
        ("ingrid", "2MK", "+2", "-6"),
        ("ken", "5HK", "+1", "-4"),
        ("ken", "KK~HK", "+2", "-4"),
        ("alex", "5[HK]", "KD +40", "+3"),
        ("blanka", "j.[4]6PP", "KD +29(+30)", "-7(-1)"),
        ("yasmine", "214PP", "KD +46", "-12"),
    ] {
        let mut achou = false;
        for m in sf6_core::moves::fighter(lutador).unwrap().moves.iter().filter(|m| m.input == golpe) {
            assert_eq!((m.get(Field::Hit), m.get(Field::Block)), (acerto, bloqueio), "{lutador} {golpe}");
            achou = true;
        }
        assert!(achou, "{lutador} {golpe}");
    }
}

/// Yasmine e Arjun, os dois primeiros do Ano 4. Fontes e contas em
/// docs/superpowers/specs/2026-12-23-yasmine-e-arjun-design.md.
#[test]
fn yasmine_e_arjun_estao_no_elenco_com_o_dano_da_2_0510() {
    for (id, dano) in [
        ("yasmine-leves-em-alon", 1360),
        ("yasmine-2mp-em-talim-od", 2790), // o 5HP cancelado no segundo acerto subiu de 400 para 600
        ("yasmine-punicao-forte", 3520),
        ("arjun-leves-em-arm-of-justice", 1100), // os 20% novos do 236LP só valem quando ele começa o combo
        ("arjun-drive-rush-com-2hp", 2532),
        ("arjun-punicao-sem-drive", 2870),
        ("arjun-punicao-com-pilar-no-canto", 4480),
    ] {
        assert_eq!(sf6(id).damage, Some(dano), "{id}");
    }
    for id in ["yasmine", "arjun"] {
        let ch = content_for("sf6").get_character(id).unwrap();
        assert_eq!(ch.release, "Ano 4");
        assert_eq!(ch.combos.len(), 12);
    }
}

/// O patch encurtou o início destes golpes; a wiki ainda mostra o velho.
#[test]
fn os_golpes_novos_trazem_o_inicio_da_nota_oficial() {
    for (lutador, golpe, inicio, antes) in [("yasmine", "214PP", "17", "20"), ("arjun", "236KK", "15", "17")] {
        let m = sf6_core::moves::fighter(lutador).unwrap().moves.iter().find(|m| m.input == golpe).unwrap();
        assert_eq!((m.get(Field::Startup), m.changed[&Field::Startup].as_str()), (inicio, antes), "{lutador} {golpe}");
    }
    let alon = sf6_core::moves::fighter("yasmine").unwrap();
    let na_defesa: Vec<&str> =
        alon.moves.iter().filter(|m| m.input == "236PP~6P").map(|m| m.get(Field::Block)).collect();
    assert_eq!(na_defesa, ["-12", "+1"], "só o Alon OD com Bayani ficou positivo");
}
