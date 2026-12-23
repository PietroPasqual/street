use sf6_core::data::{characters, get_character};
use sf6_core::moves::{
    Field, Filler, FrameMove, blockable, changed_moves, combo_changes, fighter, frames, has_frames, knockdowns,
    moves_of, okis, punish_combos, punishers, quiz_moves,
};
use sf6_core::quiz::{Dice, OnBlock, frame_question};

fn mv(who: &str, input: &str) -> &'static FrameMove {
    moves_of(who).iter().find(|m| m.input == input).unwrap_or_else(|| panic!("{who} {input}"))
}

fn inputs(list: &[&FrameMove]) -> Vec<String> {
    list.iter().map(|m| m.input.clone()).collect()
}

#[test]
fn todo_lutador_do_sf6_tem_a_tabela() {
    for c in characters() {
        let f = fighter(&c.id).unwrap_or_else(|| panic!("{}", c.id));
        assert!((15..=30).contains(&f.dash), "{}: {}", c.id, f.dash);
        for n in ["5LP", "5MP", "5HP", "5LK", "5MK", "5HK", "2LP", "2MP", "2HP", "2LK", "2MK", "2HK"] {
            let m = mv(&c.id, n);
            // o 5HP do Zangief começa quando a pessoa solta o botão
            assert!(m.on_block().is_some() && (m.startup().is_some() || c.id == "zangief"), "{} {n}", c.id);
        }
        assert!(quiz_moves(&c.id).len() > 10, "{}", c.id);
        assert!(!knockdowns(&c.id).is_empty(), "{}", c.id);
    }
    assert!(has_frames("sf6") && !has_frames("tekken8") && !has_frames("ggst"));
    assert_eq!((frames().patch.as_str(), frames().date.as_str()), ("2.0510", "17/12/2026"));
}

#[test]
fn le_os_numeros_como_a_wiki_escreve() {
    let row = |startup: &str, hit: &str, block: &str| -> FrameMove {
        serde_json::from_value(serde_json::json!(["5LP", "", "", startup, "3", "7", "13", "LH", hit, block, ""]))
            .unwrap()
    };
    let startup = |s: &str| row(s, "", "").startup();
    assert_eq!(["4", "5(9)", "14+8", "18~", "16~32"].map(startup), [4, 5, 22, 18, 16].map(Some));
    assert_eq!(["", "37 total", "5 (+Roll)", "[45]"].map(startup), [None; 4]);
    let block = |s: &str| row("4", "", s).on_block();
    assert_eq!(["-13(-28)", "+5(+7)", "0", "-19~"].map(block), [-13, 5, 0, -19].map(Some));
    assert_eq!(["", "varies"].map(block), [None; 2]);
    let kd = |s: &str| row("4", s, "").knockdown();
    assert_eq!(["KD +40(+37)", "HKD +16", "KD +30~32"].map(kd), [40, 16, 30].map(Some));
    assert_eq!(["+4", "KD", "KD -3", "KD ~"].map(kd), [None; 4]);
}

#[test]
fn linha_estragada_e_recusada() {
    assert!(serde_json::from_str::<FrameMove>(r#"["5LP","a","b"]"#).is_err());
    assert!(serde_json::from_str::<FrameMove>(r#"["5LP","","","4","3","7","13","LH","","","",{"9":"x"}]"#).is_err());
}

#[test]
fn pune_quem_comeca_a_tempo() {
    let at4 = punishers("ryu", 4);
    assert_eq!(inputs(&at4), ["5LP", "2LP"]);
    assert!(punishers("ryu", 3).is_empty());
    let at12 = punishers("ryu", 12);
    let names = inputs(&at12);
    for yes in ["5HP", "623HP", "236236K", "LPLK", "5HK"] {
        assert!(names.iter().any(|x| x == yes), "{yes}");
    }
    // no ar, sequência, estado especial, segurado e reação ao Drive Impact não são punição na hora
    assert!(names.iter().all(|x| !x.contains(['~', '.', '{', '(']) && !x.ends_with("HPHK")), "{names:?}");
    assert!(at12.windows(2).all(|w| w[0].startup() >= w[1].startup()));
    let mut once = names.clone();
    once.dedup();
    assert_eq!(once, names);
    // carga continua valendo: quem defende já está carregando
    assert!(moves_of("guile").iter().filter(|m| m.input.starts_with("[4]6")).all(|m| m.startup().is_some()));
}

#[test]
fn combos_que_punem_comecam_por_um_golpe_que_cabe() {
    use sf6_core::progress::ControlMode::{Classic, Modern};
    let ryu = get_character("ryu").unwrap();
    assert!(punish_combos(ryu, 3, Classic).is_empty());
    let six = punish_combos(ryu, 6, Classic);
    assert!(six.iter().any(|c| c.id == "ryu-punicao-media"));
    for c in &six {
        assert!(!c.input.starts_with("DR") && !c.input.starts_with("j."), "{}", c.input);
    }
    assert!(six.windows(2).all(|w| w[0].damage >= w[1].damage));
    assert!(punish_combos(ryu, 30, Classic).len() > six.len());
    let moderno = punish_combos(ryu, 30, Modern);
    assert!(moderno.windows(2).all(|w| w[0].damage_for(Modern) >= w[1].damage_for(Modern)));
}

/// A conta refeita quadro a quadro: o golpe tem de estar ativo no primeiro frame em que o rival levanta.
#[test]
fn okizeme_acerta_exatamente_na_levantada() {
    let ryu = fighter("ryu").unwrap();
    let mut seen = 0;
    for kd in 1..80 {
        let mut best = None;
        for o in okis("ryu", kd) {
            let spent: u32 = o
                .fillers
                .iter()
                .map(|f| match f {
                    Filler::Dash => ryu.dash,
                    Filler::Whiff(m) => {
                        let t = m.get(Field::Total);
                        t.split_once('(').map_or(t, |(_, x)| x.trim_end_matches(')')).parse().unwrap()
                    }
                })
                .sum();
            let active: u32 = o
                .attack
                .get(Field::Active)
                .chars()
                .take_while(char::is_ascii_digit)
                .collect::<String>()
                .parse()
                .unwrap();
            let first = spent + o.attack.startup().unwrap();
            let hits: Vec<u32> = (first..first + active).collect();
            let at = hits.iter().position(|&f| f == kd + 1);
            assert_eq!(at.map(|i| i as u32 + 1), Some(o.at), "KD +{kd}: {o:?}");
            assert_eq!(o.on_block, o.attack.on_block().map(|b| b + o.at as i32 - 1));
            assert!(o.fillers.len() <= 2);
            assert!(best.is_none_or(|b| o.on_block <= b), "KD +{kd}: fora de ordem");
            best = Some(o.on_block);
            seen += 1;
        }
    }
    assert!(seen > 200, "{seen}");
    // logo depois da queda: o 5LP do Ryu começa em 4, então pega quem levanta 3 frames depois
    assert!(okis("ryu", 3).iter().any(|o| o.fillers.is_empty() && o.attack.input == "5LP" && o.at == 1));
    assert!(okis("ninguem", 30).is_empty());
}

#[test]
fn mudancas_do_patch_dizem_como_era() {
    let m = mv("lily", "2MP");
    assert_eq!((m.get(Field::Startup), m.changed[&Field::Startup].as_str()), ("7", "8"));
    // da nota oficial, antes da wiki
    let ryu: Vec<_> = changed_moves("ryu").map(|m| m.input.as_str()).collect();
    assert_eq!(ryu, ["5HP", "5HK", "5HP~HK"]);
    for c in characters() {
        for m in changed_moves(&c.id) {
            assert!(m.changed.iter().all(|(f, old)| m.get(*f) != old), "{} {}", c.id, m.input);
        }
    }
    assert_eq!(combo_changes("lily-4hp-com-condor-spire-pesado"), ["4HP: recuperação 18(20) (era 18)"]);
    // só mudou a vantagem na defesa: o combo é o mesmo
    assert!(combo_changes("kimberly-punicao-forte").is_empty());
    let ryu = get_character("ryu").unwrap();
    assert!(ryu.combos.iter().all(|c| combo_changes(&c.id).is_empty()));
}

#[test]
fn quiz_separa_plus_safe_e_punivel() {
    use OnBlock::{Plus, Punishable, Safe};
    assert_eq!([5, 1, 0, -3, -4, -30].map(OnBlock::of), [Plus, Plus, Safe, Safe, Punishable, Punishable]);
    // o corte só vale enquanto o golpe mais rápido do jogo começar em 4 frames
    for c in characters() {
        assert!(punishers(&c.id, 3).is_empty(), "{}", c.id);
    }
}

/// Estas posturas só batem se o rival atacar: não punem um golpe que ele já terminou.
#[test]
fn postura_de_contra_ataque_nao_pune() {
    for (id, posturas) in
        [("arjun", &["22HK"][..]), ("ingrid", &["22K", "22KK"]), ("marisa", &["214K", "214KK"]), ("zangief", &["22HK"])]
    {
        let pune = inputs(&punishers(id, 20));
        assert!(!pune.is_empty(), "{id}");
        for p in posturas {
            assert!(
                sf6_core::moves::fighter(id).unwrap().moves.iter().any(|m| m.input == *p),
                "{id} {p} sumiu da tabela"
            );
            assert!(!pune.iter().any(|m| m == p), "{id} {p}");
        }
    }
    assert!(inputs(&punishers("chun-li", 20)).iter().any(|m| *m == "22HK"), "o 22HK da Chun-Li é um golpe comum");
}

#[test]
fn quiz_sorteia_sem_repetir_e_cobre_as_tres_respostas() {
    let mut dice = Dice::new(7);
    let mut last = None;
    let mut seen = [0; 3];
    for _ in 0..300 {
        let q = frame_question(&mut dice, None, last).unwrap();
        assert_ne!(Some(q), last);
        assert_eq!(OnBlock::of(q.mv.on_block().unwrap()), q.answer);
        seen[OnBlock::ALL.iter().position(|a| *a == q.answer).unwrap()] += 1;
        last = Some(q);
    }
    assert!(seen.iter().all(|&n| n > 60), "{seen:?}");
    assert_eq!(frame_question(&mut Dice::new(3), None, None), frame_question(&mut Dice::new(3), None, None));
    for c in characters() {
        let q = frame_question(&mut dice, Some(&c.id), None).unwrap();
        assert_eq!(q.fighter.id, c.id);
    }
    assert_eq!(frame_question(&mut dice, Some("ninguem"), None), None);
}

#[test]
fn so_escolhe_golpe_que_da_para_defender() {
    for c in characters() {
        let list = blockable(&c.id);
        assert!(list.len() > 20 && list.iter().all(|m| !m.is_throw()), "{}", c.id);
    }
}
