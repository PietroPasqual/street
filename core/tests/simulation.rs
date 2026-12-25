use sf6_core::data::characters;
use sf6_core::history::History;
use sf6_core::input::combo::{Step, parse_combo_for};
use sf6_core::input::fight::judge_fight;
use sf6_core::input::judge::{Break, Verdict, judge};
use sf6_core::input::log::FRAME_MS;
use sf6_core::input::sim::{Doubt, Fate, Sim};
use sf6_core::input::types::{Button, Entry};
use sf6_core::piece::cut;
use sf6_core::rhythm::rhythm;

use Button::*;

/// Faz o combo no ritmo que o app ensina e devolve os passos que a simulação reprova. `slip` atrasa cada golpe em
/// relação ao anterior; `early` adianta todos os apertos, menos o primeiro, e o jogo os guarda até a hora certa.
fn play(id: &str, steps: &[Step], slip: f64, early: f64) -> Vec<(usize, Fate)> {
    let Some(beats) = rhythm(id, steps, None) else { return vec![] };
    let mut out = vec![];
    let mut t = 0.0;
    let mut sim = Sim::open(steps, beats[0].step, 0.0);
    for b in &beats[1..] {
        t += f64::from(b.frames) + slip;
        let press = (t - early) * FRAME_MS;
        let fate = sim.fate(steps, b.step, press);
        if !matches!(fate, Fate::Comes { .. }) {
            out.push((b.step, fate));
        }
        sim = sim.next(steps, b.step, press);
    }
    out
}

#[test]
fn todo_combo_feito_no_ritmo_passa_na_simulacao() {
    for (slip, early) in [(0.0, 0.0), (1.0, 0.0), (0.0, 4.0)] {
        for c in characters() {
            for k in &c.combos {
                let failed = play(&c.id, &parse_combo_for(c, &k.input), slip, early);
                assert!(failed.is_empty(), "{} {} (+{slip}f, -{early}f): {failed:?}", c.id, k.input);
            }
        }
    }
}

fn combo(id: &str, input: &str) -> Vec<Step> {
    let fighter = characters().iter().find(|c| c.id == id).expect("lutador");
    parse_combo_for(fighter, input)
}
fn p(f: f64, dir: u8, button: Button) -> Entry {
    Entry { t: f * FRAME_MS, dir, press: vec![button], ..Entry::default() }
}
/// Um 236 que termina no botão, em `f`.
fn hadoken(f: f64, button: Button) -> Vec<Entry> {
    let d = |f: f64, dir| Entry { t: f * FRAME_MS, dir, press: vec![], ..Entry::default() };
    vec![d(f - 6.0, 2), d(f - 4.0, 3), d(f - 2.0, 6), p(f, 6, button)]
}
fn read(steps: &[Step], e: &[Entry], now: f64) -> Verdict {
    judge(steps, e, Some(now * FRAME_MS))
}
fn end(v: &Verdict) -> (Option<Break>, Option<&str>) {
    (v.finished.last().and_then(|a| a.broke), v.steps.iter().find_map(|s| s.reason.as_deref()))
}

// Ryu: o 5MP acaba em 31f e prende o rival até 38f; o 2MP encosta em 6f. Dá para apertar de 27f a 32f.
#[test]
fn link_so_vale_na_janela_do_jogo() {
    let steps = combo("ryu", "5MP, 2MP");
    let at = |gap: f64| read(&steps, &[p(0.0, 5, MP), p(gap, 2, MP)], 200.0);
    for gap in [27.0, 29.0, 31.0, 32.0] {
        let v = at(gap);
        assert!(v.success, "{gap}f: {:?}", v.steps);
        assert_eq!(v.steps[1].hint, None, "{gap}f");
    }
    // um frame para cada lado pode ser só a diferença entre os relógios: passa, com o aviso
    for gap in [26.0, 33.0] {
        assert_eq!(at(gap).steps[1].hint, Some("No limite: no jogo pode não sair"), "{gap}f");
    }
    assert_eq!(end(&at(20.0)), (Some(Break::Early), Some("Cedo: 7f antes, o jogo ignora")));
    assert_eq!(end(&at(40.0)), (Some(Break::Late), Some("Tarde: 8f depois, não pega mais")));
}

#[test]
fn aperto_cedo_demais_e_ignorado_e_da_para_repetir() {
    let steps = combo("ryu", "5MP, 2MP");
    assert!(read(&steps, &[p(0.0, 5, MP), p(15.0, 2, MP), p(30.0, 2, MP)], 60.0).success);
    // enquanto ainda dá tempo, a tentativa segue aberta
    assert!(!read(&steps, &[p(0.0, 5, MP), p(15.0, 2, MP)], 31.0).done);
}

#[test]
fn a_tentativa_cai_assim_que_o_rival_se_solta() {
    let steps = combo("ryu", "5MP, 2MP");
    assert!(!read(&steps, &[p(0.0, 5, MP)], 33.0).done);
    assert_eq!(end(&read(&steps, &[p(0.0, 5, MP)], 34.0)).0, Some(Break::Missing));
}

#[test]
fn esbarrar_num_botao_com_o_golpe_correndo_nao_quebra_o_combo() {
    // o 2MP do Ryu não emenda em nada: o LP no meio dele não sai
    let steps = combo("ryu", "2MP, 2LP");
    assert!(read(&steps, &[p(0.0, 2, MP), p(12.0, 2, HK), p(32.0, 2, LP)], 80.0).success);
    // com o movimento de um especial, sairia
    let mut e = vec![p(0.0, 2, MP)];
    e.extend(hadoken(14.0, HP));
    e.push(p(32.0, 2, LP));
    assert!(!read(&steps, &e, 80.0).success);
    // depois que o golpe acaba, o botão errado sai
    assert_eq!(end(&read(&steps, &[p(0.0, 2, MP), p(33.0, 2, HK)], 80.0)).0, Some(Break::Button));
}

#[test]
fn cancelamento_fecha_no_frame_do_golpe() {
    // o 2MK do Ryu aceita cancelar até 21f
    let steps = combo("ryu", "2MK > 236HP");
    let at = |gap: f64| {
        let mut e = vec![p(0.0, 2, MK)];
        e.extend(hadoken(gap, HP));
        read(&steps, &e, 200.0)
    };
    assert!(at(21.0).success);
    assert_eq!(end(&at(25.0)), (Some(Break::Late), Some("Tarde: 4f depois, não cancela")));
}

#[test]
fn counter_e_drive_rush_prendem_o_rival_por_mais_tempo() {
    let late = |input: &str| {
        let steps = combo("ryu", input);
        read(&steps, &[p(0.0, 5, MP), p(36.0, 2, MP)], 200.0).success
    };
    assert!(!late("5MP, 2MP"));
    assert!(late("PC 5MP, 2MP"));
    let rush = combo("ryu", "DR 5MP, 2MP");
    let parry = Entry { t: 0.0, dir: 5, press: vec![MP, MK], ..Entry::default() };
    assert!(read(&rush, &[parry, p(30.0, 5, MP), p(66.0, 2, MP)], 200.0).success);
}

#[test]
fn na_luta_e_num_trecho_do_meio_ninguem_sabe_como_o_primeiro_golpe_pegou() {
    let steps = combo("ryu", "5MP, 2MP");
    let e = [p(0.0, 5, MP), p(36.0, 2, MP)];
    let fight = judge_fight(&steps, &e, Some(200.0 * FRAME_MS));
    assert!(fight.attempts.iter().all(|a| a.attempt.success), "{:?}", fight.attempts);
    // no trecho, só quando o que ficou de fora muda como ele pega: Drive Rush, Punish Counter, rival no ar
    for (input, piece) in
        [("DR 5MP, 2MP", (1, 2)), ("PC 5MP, 2MP, 2LP", (1, 2)), ("CH 5MP, 2MP, 2LP", (1, 2)), ("2HK, 5MP, 2MP", (1, 2))]
    {
        assert!(read(&cut(&combo("ryu", input), piece), &e, 200.0).success, "{input}");
    }
    let v = read(&cut(&combo("ryu", "2HP, 5MP, 2MP"), (1, 2)), &e, 200.0);
    assert_eq!(end(&v).0, Some(Break::Late), "depois de um golpe comum, o tempo é o do combo inteiro");
    // cedo demais não depende disso
    assert!(!judge_fight(&steps, &[p(0.0, 5, MP), p(15.0, 2, MP)], Some(200.0 * FRAME_MS)).attempts[0].attempt.success);
}

#[test]
fn o_que_a_pessoa_viu_pegar_vale_mais_que_a_simulacao() {
    let mut steps = combo("ryu", "5MP, 2MP");
    let e = [p(0.0, 5, MP), p(40.0, 2, MP)];
    let failed = *read(&steps, &e, 200.0).finished.last().expect("tentativa");
    assert_eq!(failed.failed_step, Some(1));
    let mut history = History::default();
    history.teach("x", 2, 1, failed.off.expect("falhou só no tempo"));
    let practice = history.practice("x").expect("combo");
    assert_eq!((practice.taught(2), practice.taught(3)), (1, 0));
    practice.prove(&mut steps);
    assert!(read(&steps, &e, 200.0).success);
    assert!(!read(&steps, &[p(0.0, 5, MP), p(46.0, 2, MP)], 200.0).success);
    // continua salvo, e dá para voltar atrás
    let saved = sf6_core::history::save_history(&history);
    assert_eq!(sf6_core::history::load_history(Some(&saved)), history);
    history.forget_confirmed("x");
    assert_eq!(history.practice("x").map(|p| p.taught(2)), Some(0));
}

// O 2MK do Ryu acaba em 38f, e a tentativa sem o Hadoken cai antes disso.
#[test]
fn recomecar_so_vale_quando_o_golpe_que_falhou_termina() {
    let steps = combo("ryu", "2MK > 236HP");
    let again = |at: f64| {
        let mut e = vec![p(0.0, 2, MK), p(at, 2, MK)];
        e.extend(hadoken(at + 10.0, HP));
        read(&steps, &e, 200.0)
    };
    assert_eq!(end(&read(&steps, &[p(0.0, 2, MK)], 31.0)).0, Some(Break::Missing));
    // no jogo este 2MK não sai
    let early = again(26.0);
    assert_eq!((early.success, early.finished.len()), (false, 1));
    // a partir daqui o jogo guarda o aperto, e a tentativa nova vale
    let v = again(35.0);
    assert_eq!((v.success, v.finished.len()), (true, 2));
}

#[test]
fn yasmine_e_arjun_tambem_tem_os_tempos_do_jogo() {
    // o soco forte abaixado do Arjun acaba 51 frames depois do aperto, já com a pausa do impacto
    let arjun = combo("arjun", "2HP > 236MP");
    assert_eq!(arjun[0].game.map(|g| (g.startup, g.over)), Some((10, 51)));
    // de que golpes a wiki não dá um tempo certo: o Treino não reprova por eles
    let loose = combo("arjun", "623HP, 22HK~P");
    assert!(loose.iter().all(|s| s.game.is_none()));
    let yasmine = combo("yasmine", "5MP~MP > 214PP");
    assert_eq!(yasmine[1].game.map(|g| g.over), Some(53));
    assert!(yasmine[2].game.is_none(), "o início do 214PP mudou no patch e a wiki não diz quando ele acaba");
}

// O rival invisível: parado até apanhar, e a distância nunca reprova. O que conta é o tempo e o estado dele.

fn motion(at: f64, dirs: &[u8], button: Button) -> Vec<Entry> {
    let n = dirs.len();
    let mut e: Vec<Entry> = (dirs.iter().enumerate())
        .map(|(i, &dir)| Entry { t: (at - 2.0 * (n - i) as f64) * FRAME_MS, dir, press: vec![], ..Entry::default() })
        .collect();
    e.push(p(at, dirs[n - 1], button));
    e
}

#[test]
fn especial_que_so_corta_em_super_faz_o_seguinte_esperar() {
    // o 236HK do Ryu acaba em 70f, e no jogo só o Super corta ele
    let steps = combo("ryu", "236HK, 623MP");
    let at = |gap: f64| {
        let mut e = motion(0.0, &[2, 3, 6], HK);
        e.extend(motion(gap, &[6, 2, 3], MP));
        read(&steps, &e, 400.0)
    };
    assert_eq!(end(&at(30.0)), (Some(Break::Early), Some("Cedo: 36f antes, o jogo ignora")));
    assert!(at(70.0).success, "{:?}", at(70.0).steps);
    let into_super = combo("ryu", "623MP > 236236K");
    let sim = Sim::open(&into_super, 0, 0.0);
    assert!(matches!(sim.fate(&into_super, 1, 12.0 * FRAME_MS), Fate::Comes { .. }));
}

#[test]
fn sem_o_tempo_certo_so_reprova_o_que_com_certeza_saiu_cedo() {
    // depois do Super do Ed ninguém sabe o frame exato, mas antes de 35f ele ainda está no golpe
    let steps = combo("ed", "214214LP, 623HP");
    let sim = Sim::open(&steps, 0, 0.0);
    let at = |f: f64| sim.fate(&steps, 1, f * FRAME_MS);
    assert_eq!(at(10.0), Fate::Busy);
    for f in [31.0, 60.0, 180.0] {
        assert!(matches!(at(f), Fate::Comes { .. }), "{f}f: {:?}", at(f));
    }
    // o jogo ignora o aperto, e dá para apertar de novo
    let steps = combo("juri", "j.HK, 5HP");
    let e = |gaps: &[f64]| {
        let mut e = vec![p(0.0, 8, HK)];
        e.extend(gaps.iter().map(|&g| p(g, 5, HP)));
        read(&steps, &e, 200.0)
    };
    assert_eq!(end(&e(&[6.0])), (Some(Break::Early), Some("Cedo: o golpe anterior ainda não acabou")));
    assert!(e(&[6.0, 28.0]).success);
}

#[test]
fn golpe_com_espera_nao_pega_emendado_direto() {
    let steps = combo("ken", "236KK~dl.6HK");
    let at = |f: f64| Sim::open(&steps, 0, 0.0).fate(&steps, 1, f * FRAME_MS);
    assert_eq!(at(15.0), Fate::Rushed);
    assert!(matches!(at(35.0), Fate::Comes { .. }));
}

#[test]
fn rival_que_caiu_e_levantou_ja_se_defende() {
    // o 214LP do Luke derruba até 93f, e o 214HP leva 22f para encostar
    let steps = combo("luke", "214LP, 214HP");
    let at = |gap: f64| {
        let mut e = motion(0.0, &[2, 1, 4], LP);
        e.extend(motion(gap, &[2, 1, 4], HP));
        read(&steps, &e, 400.0)
    };
    assert_eq!((at(58.0).success, at(58.0).steps[1].hint), (true, None));
    // demorou, mas ainda pode dar: passa com o aviso
    assert_eq!((at(69.0).success, at(69.0).steps[1].hint), (true, Some("Rival caindo: no jogo pode não pegar")));
    assert_eq!(end(&at(76.0)), (Some(Break::Late), Some("Tarde: 5f depois, o rival já levantou")));
}

#[test]
fn o_que_a_pessoa_viu_pegar_tambem_vence_o_rival_invisivel() {
    let mut steps = combo("ken", "236KK~dl.6HK");
    steps[1].proven = Some(15);
    let fate = Sim::open(&steps, 0, 0.0).fate(&steps, 1, 15.0 * FRAME_MS);
    assert_eq!(fate, Fate::Comes { doubt: None });
    let mut steps = combo("ed", "214214LP, 623HP");
    steps[1].proven = Some(20);
    let fate = Sim::open(&steps, 0, 0.0).fate(&steps, 1, 20.0 * FRAME_MS);
    assert_eq!(fate, Fate::Comes { doubt: None });
}

#[test]
fn no_ritmo_do_app_o_rival_nunca_esta_baixo_demais() {
    for c in characters() {
        for k in &c.combos {
            let steps = parse_combo_for(c, &k.input);
            let Some(beats) = rhythm(&c.id, &steps, None) else { continue };
            let mut t = 0.0;
            let mut sim = Sim::open(&steps, beats[0].step, 0.0);
            for b in &beats[1..] {
                t += f64::from(b.frames) * FRAME_MS;
                let fate = sim.fate(&steps, b.step, t);
                assert_ne!(fate, Fate::Comes { doubt: Some(Doubt::Falling) }, "{} {}", c.id, k.input);
                sim = sim.next(&steps, b.step, t);
            }
        }
    }
}
