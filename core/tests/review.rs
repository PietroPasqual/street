//! A Revisão da Luta: o que cada momento conta, o que ele manda treinar e o resumo do que mais quebrou.
use sf6_core::hud::Mode;
use sf6_core::input::combo::{Step, parse_combo};
use sf6_core::input::fight::{FightAttempt, judge_fight};
use sf6_core::input::judge::{Attempt, Break, Cause};
use sf6_core::input::log::FRAME_MS;
use sf6_core::input::types::{Button, Entry};
use sf6_core::review::{DrillTarget, FightLog, FightMoment, MAX_MOMENTS, moment, summarize_fight};
use sf6_core::session::Side;

use Button::*;

const COMBO: &str = "2MK > 236HP";

fn attempt(broke: Break, cause: Cause) -> FightAttempt {
    FightAttempt {
        attempt: Attempt { hits: 1, failed_step: Some(1), broke: Some(broke), ..Attempt::default() },
        side: Some(Side::P2),
        cause: Some(cause),
        executed: vec![],
    }
}
fn success(edge: Option<(usize, &'static str)>) -> FightAttempt {
    FightAttempt {
        attempt: Attempt { hits: 2, success: true, edge, ..Attempt::default() },
        side: Some(Side::P1),
        cause: None,
        executed: vec![],
    }
}
fn read(combo: &str, a: &FightAttempt) -> FightMoment {
    moment(&parse_combo(combo), a, 0.0)
}
/// O que a pessoa fez e o que melhorar, numa linha só.
fn text(combo: &str, a: &FightAttempt) -> String {
    let card = read(combo, a).card;
    format!("{} | {} | {}", card.headline, card.what_you_did, card.how_to_improve)
}
fn has(text: &str, parts: &[&str]) {
    for part in parts {
        assert!(text.contains(part), "faltou {part:?} em {text:?}");
    }
}

#[test]
fn cedo_diz_quantos_frames_e_manda_esperar() {
    let t = text("5MP, 5MP", &attempt(Break::Early, Cause::Early(6)));
    has(&t, &["Cedo", "6f antes", "o jogo ignorou", "ritmo"]);
}

#[test]
fn tarde_separa_o_cancelamento_do_link() {
    let cancel = text(COMBO, &attempt(Break::Late, Cause::Closed(15)));
    has(&cancel, &["Tarde", "2MK", "15f depois", "cancelamento", "↓↘→", "durante"]);
    let link = text("5MP, 5MP", &attempt(Break::Late, Cause::TooLate(3)));
    has(&link, &["Tarde", "3f depois", "defender", "Antecipe"]);
}

#[test]
fn o_rival_invisivel_tem_os_proprios_conselhos() {
    let rushed = text("236KK~dl.6HK", &attempt(Break::Early, Cause::Rushed));
    has(&rushed, &["Cedo", "direto", "atraso"]);
    let up = text("214LP, 214HP", &attempt(Break::Late, Cause::GotUp(5)));
    has(&up, &["Tarde", "5f depois", "levantado"]);
    let falling = read("214LP, 214HP", &success(Some((1, "Rival caindo: no jogo pode não pegar")))).card;
    has(&falling.what_you_did, &["214HP", "caindo"]);
    assert!(falling.drill.is_some());
}

#[test]
fn movimento_explica_a_carga_a_direcao_o_drive_rush_e_a_versao_od() {
    let charge = Cause::ShortCharge { hold: '4', held: 30, need: 45 };
    has(&text("2MK > [4]6HP", &attempt(Break::Motion, charge)), &["30f", "45f", "←"]);

    let missing = Cause::Motion { missing: "3".into(), motion: "236".into() };
    has(&text(COMBO, &attempt(Break::Motion, missing)), &["faltou ↘", "↓↘→", "no lado P2", "HP"]);

    let back = text("5MP > DR~5MP", &attempt(Break::Motion, Cause::RushBack));
    has(&back, &["trás", "Drive Rush", "neutro"]);

    let od = Cause::Overdrive { expected: "HP".into(), got: vec![MP, HP] };
    has(&text(COMBO, &attempt(Break::Motion, od)), &["MP+HP", "versão OD", "barra de Drive"]);
}

#[test]
fn botao_e_golpe_que_nao_veio() {
    let button = Cause::Button { expected: "HP".into(), got: vec![LP] };
    has(&text(COMBO, &attempt(Break::Button, button)), &["veio LP", "no lugar de HP", "2MK", "236HP"]);

    has(&text(COMBO, &attempt(Break::Missing, Cause::NeverCame)), &["Depois de 2MK", "não veio", "Confirmação"]);
    // sem cancelamento não há o que confirmar: a tela de Confirmação nem oferece este combo
    let link = text("5MP, 5MP", &attempt(Break::Missing, Cause::NeverCame));
    assert!(!link.contains("Confirmação"), "{link}");
}

#[test]
fn todo_motivo_vira_um_cartao_completo() {
    let causes = [
        Cause::Direction { expected: "2".into(), got: 6 },
        Cause::Standing { held: '2' },
        Cause::Spin,
        Cause::NoCharge { hold: '4', again: false },
        Cause::NoCharge { hold: '4', again: true },
        Cause::LostCharge,
        Cause::AfterCharge { missing: "6".into() },
        Cause::Missing("Faltou o Super".into()),
        Cause::TooSlow { ms: 1200 },
    ];
    for cause in causes {
        let broke =
            if matches!(cause, Cause::Missing(_) | Cause::TooSlow { .. }) { Break::Missing } else { Break::Motion };
        let card = read(COMBO, &attempt(broke, cause.clone())).card;
        for part in [&card.headline, &card.what_you_did, &card.how_to_improve] {
            assert!(!part.is_empty() && !part.contains(".."), "{cause:?}: {part:?}");
        }
        assert_eq!(card.drill, Some(DrillTarget { step: 1, side: Some(Side::P2) }), "{cause:?}");
    }
}

#[test]
fn acerto_limpo_nao_manda_treinar_e_o_da_beirada_manda() {
    let clean = read(COMBO, &success(None));
    assert_eq!((clean.card.drill, clean.edge_warning.clone()), (None, None));
    has(&clean.card.what_you_did, &["no lado P1"]);
    // o app lê os comandos, não o jogo: nunca diz que o combo pegou
    assert!(!clean.card.how_to_improve.to_lowercase().contains("combate"));

    let edge = read(COMBO, &success(Some((1, "No limite: no jogo pode não sair"))));
    assert_eq!(edge.card.drill, Some(DrillTarget { step: 1, side: Some(Side::P1) }));
    assert!(edge.success && edge.edge_warning.is_some());
    has(&edge.card.what_you_did, &["236HP", "no limite"]);
}

#[test]
fn drive_rush_com_baixo_segurado_tem_o_proprio_conselho() {
    let m = read("5MP > DR~5MP", &success(Some((1, "Baixo segurado: no jogo pode não sair"))));
    has(&m.card.what_you_did, &["baixo segurado"]);
    has(&m.card.how_to_improve, &["Solte"]);
}

#[test]
fn sem_lado_o_cartao_nao_inventa_um() {
    let mut a = success(None);
    a.side = None;
    assert!(!text(COMBO, &a).contains("lado"));
    let mut a = attempt(Break::Motion, Cause::Motion { missing: "3".into(), motion: "236".into() });
    a.side = None;
    assert!(!text(COMBO, &a).contains("lado"));
}

fn log_with(steps: &[Step], attempts: &[FightAttempt]) -> FightLog {
    let mut log = FightLog::new(0.0);
    attempts.iter().for_each(|a| log.record(steps, a));
    log
}

#[test]
fn a_gravacao_guarda_os_ultimos_momentos_e_a_conta_inteira() {
    let steps = parse_combo(COMBO);
    let many: Vec<FightAttempt> = (0..MAX_MOMENTS + 5)
        .map(|i| {
            let mut a = success(None);
            a.attempt.started_at = i as f64 * 1000.0;
            a
        })
        .collect();
    let log = log_with(&steps, &many);
    assert_eq!((log.moments().len(), log.total().attempts as usize), (MAX_MOMENTS, MAX_MOMENTS + 5));
    assert_eq!(log.dropped(), 5);
    // saíram os mais antigos
    assert_eq!(log.moments().next().map(|m| m.elapsed_s), Some(5));
    assert!(log_with(&steps, &[]).is_empty());
}

#[test]
fn o_resumo_aponta_o_que_mais_quebrou() {
    let steps = parse_combo("5MP, 2MK > 236HP");
    let at = |step: usize, broke: Break, cause: Cause| {
        let mut a = attempt(broke, cause);
        a.attempt.failed_step = Some(step);
        a
    };
    let attempts = [
        at(2, Break::Late, Cause::Closed(4)),
        success(None),
        at(2, Break::Late, Cause::Closed(9)),
        at(1, Break::Early, Cause::Early(2)),
    ];
    let log = log_with(&steps, &attempts);
    let s = summarize_fight(&steps, log.moments());
    assert_eq!((s.attempts, s.hits), (4, 1));
    let worst = s.worst.expect("houve erros");
    assert_eq!((worst.step, worst.broke, worst.times), (2, Break::Late, 2));
    has(&worst.text, &["passo 3", "236HP", "tarde", "2 de 3"]);
}

#[test]
fn no_empate_vale_o_passo_que_vem_antes_e_sem_erro_nao_ha_gargalo() {
    let steps = parse_combo("5MP, 2MK > 236HP");
    let mut late = attempt(Break::Late, Cause::Closed(4));
    late.attempt.failed_step = Some(2);
    let early = attempt(Break::Early, Cause::Early(2));
    let log = log_with(&steps, &[late, early]);
    assert_eq!(summarize_fight(&steps, log.moments()).worst.map(|w| w.step), Some(1));
    let clean = log_with(&steps, &[success(None)]);
    assert_eq!(summarize_fight(&steps, clean.moments()).worst, None);
}

#[test]
fn da_leitura_da_luta_ate_o_cartao() {
    // rasteira e Hadoken sem a diagonal, olhando para a esquerda, dez segundos depois de começar a gravar
    let d = |f: f64, dir: u8| Entry { t: 10_000.0 + f * FRAME_MS, dir, press: vec![], ..Entry::default() };
    let p = |f: f64, dir: u8, b: Button| Entry { press: vec![b], ..d(f, dir) };
    let entries = [d(0.0, 2), p(1.0, 2, MK), d(12.0, 5), d(13.0, 4), p(14.0, 4, HP), d(18.0, 5)];
    let steps = parse_combo(COMBO);
    let fight = judge_fight(&steps, &entries, Some(12_000.0));
    let log = log_with(&steps, &fight.attempts);
    let m = log.moments().next().expect("a tentativa conta");
    assert_eq!((m.elapsed_s, m.side, m.failed_step, m.broke), (10, Some(Side::P2), Some(1), Some(Break::Motion)));
    has(&m.card.what_you_did, &["faltou ↘", "no lado P2"]);
    assert_eq!(m.executed.last().map(|e| e.dir), Some(6));
}

#[test]
fn na_luta_a_janela_e_so_um_selo() {
    assert_eq!(Mode::Fight.size(), (220, 36));
}

#[test]
fn parar_na_hora_de_cancelar_nao_e_erro_de_execucao() {
    let steps = parse_combo("5MP, 2MK > 236HP, 5HP");
    let stopped = |step: usize, broke: Break| {
        let mut a = attempt(broke, Cause::NeverCame);
        (a.attempt.failed_step, a.attempt.hits) = (Some(step), step);
        a
    };
    let card = moment(&steps, &stopped(2, Break::Missing), 0.0).card;
    has(&card.headline, &["Parou antes de terminar", "passo 3"]);
    has(&card.what_you_did, &["2MK", "236HP", "defendeu"]);
    has(&card.how_to_improve, &["Confirmação"]);
    // num passo qualquer, continua sendo um golpe que não veio
    has(&moment(&steps, &stopped(3, Break::Missing), 0.0).card.headline, &["Não veio"]);
    // e quem segura duas vezes não tem ali o seu gargalo
    let mut late = attempt(Break::Late, Cause::Closed(4));
    late.attempt.failed_step = Some(2);
    let log = log_with(&steps, &[stopped(2, Break::Missing), stopped(2, Break::Missing), late]);
    let worst = summarize_fight(&steps, log.moments()).worst.expect("um erro");
    assert_eq!((worst.broke, worst.times), (Break::Late, 1));
    has(&worst.text, &["no único erro"]);
    let held = log_with(&steps, &[stopped(2, Break::Missing)]);
    assert_eq!(summarize_fight(&steps, held.moments()).worst, None);
}

#[test]
fn super_pela_metade_diz_o_movimento() {
    let cause = Cause::HalfSuper { label: "SA1".into(), motion: "236236".into() };
    has(&text("5HP > SA1", &attempt(Break::Motion, cause)), &["só uma parte", "↓↘→↓↘→"]);
}

#[test]
fn botao_solto_cedo_manda_segurar() {
    use sf6_core::input::layout::Layout;
    let steps = Layout::Xko.parse_plain("5M > 2[H]");
    let card = moment(&steps, &attempt(Break::Motion, Cause::Tapped), 0.0).card;
    has(&format!("{} | {}", card.what_you_did, card.how_to_improve), &["cedo demais", "2[H]", "segurando"]);
}
