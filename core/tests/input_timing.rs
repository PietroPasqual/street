//! Tempos do jogo e fim do combo: o que o juiz aprova e reprova, dos dois lados de cada limite.
use sf6_core::data::{Character, characters};
use sf6_core::input::combo::{Loosely, Step, parse_combo, parse_combo_for};
use sf6_core::input::judge::{Break, Verdict, judge, short_reason};
use sf6_core::input::log::FRAME_MS;
use sf6_core::input::types::{Button, Entry};

use sf6_core::rhythm::rhythm;

use Button::*;

/// Tempos em frames, como o jogo conta.
fn d(f: f64, dir: u8) -> Entry {
    Entry { t: f * FRAME_MS, dir, press: vec![], ..Entry::default() }
}
fn p(f: f64, dir: u8, press: &[Button]) -> Entry {
    Entry { t: f * FRAME_MS, dir, press: press.to_vec(), ..Entry::default() }
}
fn at(f: f64) -> Option<f64> {
    Some(f * FRAME_MS)
}
fn who(id: &str) -> &'static Character {
    characters().iter().find(|c| c.id == id).expect("lutador")
}
fn combo(id: &str, input: &str) -> Vec<Step> {
    parse_combo_for(who(id), input)
}
fn why(v: &Verdict) -> &str {
    v.steps.iter().find_map(|s| s.reason.as_deref()).unwrap_or("")
}
/// Um normal na direção `dir` e, `gap` frames depois, um 236 com `end`.
fn cancel(dir: u8, normal: Button, gap: f64, end: Button) -> Vec<Entry> {
    vec![
        d(0.0, dir),
        p(1.0, dir, &[normal]),
        d(gap - 6.0, 2),
        d(gap - 4.0, 3),
        d(gap - 2.0, 6),
        p(1.0 + gap, 6, &[end]),
    ]
}

#[test]
fn cancelamento_tem_limite_pela_forca_do_normal() {
    for (input, dir, normal, limit) in
        [("5LP > 236HP", 5, LP, 24.0), ("2MK > 236HP", 2, MK, 30.0), ("5HP > 236LP", 5, HP, 36.0)]
    {
        let end = if normal == HP { LP } else { HP };
        assert!(judge(&parse_combo(input), &cancel(dir, normal, limit, end), None).success, "{input} no limite");
        let v = judge(&parse_combo(input), &cancel(dir, normal, limit + 2.0, end), None);
        assert_eq!(why(&v), "Tarde: 2f depois, não cancela", "{input}");
        assert_eq!(v.finished[0].broke, Some(Break::Late));
    }
}

#[test]
fn o_limite_novo_nao_vale_fora_do_cancelamento() {
    // vírgula (link), til (sequência) e normal em normal seguem com o tempo de antes
    for input in ["2MK, 236HP", "2MK ~ 236HP"] {
        assert!(judge(&parse_combo(input), &cancel(2, MK, 45.0, HP), None).success, "{input}");
    }
    assert!(judge(&parse_combo("2LP > 5MP"), &[p(0.0, 2, &[LP]), p(40.0, 5, &[MP])], None).success);
    // o segundo golpe de uma sequência tem janela própria
    let e = [p(0.0, 5, &[HK]), p(20.0, 5, &[HP]), d(60.0, 2), d(62.0, 3), d(64.0, 6), p(66.0, 6, &[LP])];
    assert!(judge(&parse_combo("5HK~HP > 236P"), &e, None).success);
}

#[test]
fn normal_com_janela_maior_no_jogo_entra_na_lista_de_excecoes() {
    // 4HP do Sagat bate duas vezes e cancela no segundo golpe
    let e = |gap| cancel(4, HP, gap, LP);
    assert!(judge(&combo("sagat", "4HP > 236LP"), &e(44.0), None).success);
    assert!(!judge(&combo("sagat", "4HP > 236LP"), &e(55.0), None).success);
    assert!(!judge(&combo("ryu", "4HP > 236LP"), &e(46.0), None).success);
}

#[test]
fn atraso_de_proposito_ganha_folga_no_cancelamento() {
    assert!(judge(&parse_combo("2MK > dl.236HP"), &cancel(2, MK, 50.0, HP), None).success);
}

#[test]
fn sem_o_golpe_seguinte_o_cancelamento_vence_no_limite_dele() {
    let steps = parse_combo("2MK > 236HP");
    let e = [d(0.0, 2), p(1.0, 2, &[MK])];
    assert!(!judge(&steps, &e, at(30.0)).done);
    let v = judge(&steps, &e, at(33.0));
    assert_eq!(why(&v), "Demorou demais: o próximo golpe não veio.");
    assert_eq!(v.finished[0].broke, Some(Break::Missing));
}

/// 5HP > 236P e, `gap` frames depois, o Super pedido em `dirs`.
fn into_super(dirs: &[u8], end: &[Button]) -> Vec<Entry> {
    let mut e = cancel(5, HP, 20.0, LP);
    let mut t = 24.0;
    for &dir in dirs {
        e.push(d(t, dir));
        t += 2.0;
    }
    e.push(p(t, *dirs.last().unwrap_or(&5), end));
    e
}

#[test]
fn o_combo_so_fecha_depois_do_super() {
    let steps = combo("ryu", "5HP > 236LP > SA3");
    assert!(steps[2].verifiable, "no fim do combo o Super é lido");
    let before = judge(&steps, &cancel(5, HP, 20.0, LP), at(30.0));
    assert!(!before.done && !before.success, "sem o Super, o combo ainda não saiu");
    // o SA3 do Ryu é 236236K; a meia-lua do especial cancelado já vale como a primeira
    assert!(judge(&steps, &into_super(&[2, 3, 6, 2, 3, 6], &[HK]), None).success);
    assert!(judge(&steps, &into_super(&[2, 3, 6], &[LK]), None).success);
    // botão da outra família ou movimento pela metade: ninguém é reprovado na hora
    let half = "Faltou o SA3: faça ↓↘→↓↘→ inteiro";
    for (e, reason) in [(into_super(&[2, 3, 6], &[HP]), "Faltou o SA3"), (into_super(&[6], &[HK]), half)] {
        assert!(!judge(&steps, &e, at(60.0)).done);
        let v = judge(&steps, &e, at(200.0));
        assert_eq!((v.done, why(&v)), (true, reason));
    }
}

#[test]
fn super_por_comando_tambem_e_lido_no_fim() {
    let steps = combo("ryu", "5HP > 236236P");
    let e = [d(0.0, 5), p(1.0, 5, &[HP]), d(9.0, 2), d(11.0, 3), d(13.0, 6), d(15.0, 2), d(17.0, 3), d(19.0, 6)];
    assert!(judge(&steps, &[&e[..], &[p(20.0, 6, &[LP])]].concat(), None).success);
    let v = judge(&steps, &[p(0.0, 5, &[HP])], at(80.0));
    assert_eq!(why(&v), "Faltou o Super");
}

#[test]
fn super_com_dois_comandos_no_mesmo_nivel_aceita_qualquer_um() {
    let steps = combo("akuma", "5HP > 236LP > SA1");
    assert!(judge(&steps, &into_super(&[2, 3, 6], &[LP]), None).success);
    assert!(judge(&steps, &into_super(&[2, 3, 6], &[HK]), None).success);
}

#[test]
fn o_giro_do_super_aproveita_o_movimento_do_especial() {
    assert!(judge(&combo("zangief", "5HP > 236LP > SA3"), &into_super(&[2, 4, 8, 6], &[HP]), None).success);
}

#[test]
fn recomecar_enquanto_o_super_nao_vem_vale_como_tentativa_nova() {
    let steps = combo("ryu", "2MK > 236LP > SA3");
    let mut e = cancel(2, MK, 20.0, LP);
    e.extend([d(50.0, 2), p(52.0, 2, &[MK]), d(60.0, 3), d(62.0, 6), p(64.0, 6, &[LP])]);
    e.extend([d(66.0, 2), d(68.0, 3), d(70.0, 6), p(72.0, 6, &[HK])]);
    // o Super da segunda ainda cabe no tempo da primeira: na dúvida, aprova
    assert!(judge(&steps, &e, None).success);
    let mut late = cancel(2, MK, 20.0, LP);
    late.extend([d(50.0, 2), p(52.0, 2, &[MK])]);
    let v = judge(&steps, &late, at(115.0));
    assert_eq!(v.finished.iter().map(|a| a.failed_step).collect::<Vec<_>>(), [Some(2), Some(1)]);
}

#[test]
fn golpe_no_ar_do_fim_pede_direcao_para_cima_e_o_botao() {
    let steps = parse_combo("5HK, j.HP");
    assert!(steps[1].verifiable);
    let jump = |up: f64| vec![p(0.0, 5, &[HK]), d(up, 9), d(up + 5.0, 5), p(up + 30.0, 5, &[HP])];
    assert!(judge(&steps, &jump(20.0), None).success);
    let grounded = [p(0.0, 5, &[HK]), p(40.0, 5, &[HP])];
    let v = judge(&steps, &grounded, at(300.0));
    assert_eq!(why(&v), "Faltou o golpe no ar");
    // depois de um especial ou de outro golpe no ar, o lutador já está no ar
    let tail = [p(0.0, 5, &[HP]), d(10.0, 2), d(12.0, 3), d(14.0, 6), p(16.0, 6, &[LP]), p(50.0, 5, &[HP])];
    assert!(judge(&parse_combo("5HP > 236P > j.HP"), &tail, None).success);
}

#[test]
fn no_meio_do_combo_o_drive_rush_tambem_e_conferido() {
    let steps = parse_combo("5HP > DRC 5MP > 236LP");
    let tail = |t: f64| [p(t, 5, &[MP]), d(t + 8.0, 2), d(t + 10.0, 3), d(t + 12.0, 6), p(t + 14.0, 6, &[LP])];
    let with = |middle: &[Entry]| {
        let mut e = vec![p(0.0, 5, &[HP])];
        e.extend_from_slice(middle);
        e.extend(tail(45.0));
        judge(&steps, &e, at(300.0))
    };
    assert!(with(&[p(15.0, 5, &[MP, MK])]).success, "Parry no cancelamento");
    assert!(with(&[p(15.0, 5, &[MP]), p(18.0, 5, &[MK])]).success, "MP e MK com folga entre eles");
    assert!(with(&[d(12.0, 6), d(16.0, 5), d(20.0, 6), d(26.0, 5)]).success, "corrida com dois toques");
    assert!(with(&[d(12.0, 6), d(16.0, 5), d(20.0, 6), p(22.0, 6, &[MP, MK]), d(26.0, 5)]).success, "os dois");
    // sem o Drive Rush, a quebra é dita nele, e não no golpe seguinte
    let v = with(&[]);
    assert_eq!(v.finished[0].failed_step, Some(1));
    assert_eq!(why(&v), "Faltou o Drive Rush");
    assert_eq!(why(&with(&[p(40.0, 5, &[MP, MK])])), "Tarde: 4f depois, não cancela");
}

#[test]
fn no_meio_do_combo_o_super_e_o_golpe_no_ar_tambem_sao_conferidos() {
    let steps = combo("ryu", "5HP > SA2, 5MP");
    let e = |end: &[Button]| {
        vec![
            p(0.0, 5, &[HP]),
            d(6.0, 2),
            d(8.0, 1),
            d(10.0, 4),
            d(12.0, 2),
            d(14.0, 1),
            d(15.0, 4),
            p(16.0, 4, end),
            d(20.0, 5),
            p(200.0, 5, &[MP]),
        ]
    };
    assert!(judge(&steps, &e(&[LP]), None).success);
    assert_eq!(why(&judge(&steps, &e(&[LK]), at(210.0))), "Faltou o SA2");

    // pulo com dois golpes e a queda com um golpe no chão
    let steps = parse_combo("j.MP > j.HP, 2MK");
    let e = [d(0.0, 9), d(5.0, 5), p(25.0, 5, &[MP]), p(38.0, 5, &[HP]), d(70.0, 2), p(75.0, 2, &[MK])];
    assert!(judge(&steps, &e, None).success);
    // sem pular, a tentativa nem começa
    assert_eq!(judge(&steps, &e[2..], None).started_at, None);
}

/// Faz o combo no ritmo que o app ensina. Golpes de carga ficam de fora; para os Supers de carga, trás fica segurado
/// desde o começo.
fn perform(fighter: &str, steps: &[Step]) -> Vec<Entry> {
    let beats = rhythm(fighter, steps, None);
    let wait = |i: usize| {
        let beat = beats.as_ref().and_then(|b| b.iter().find(|b| b.step == i));
        beat.map_or(20.0, |b| f64::from(b.frames)).max(8.0)
    };
    let digits = |motion: &str| -> Vec<u8> {
        match motion {
            "" | "5" => vec![5],
            "22" => vec![2, 5, 2],
            "360" => vec![6, 3, 2, 1, 4, 7, 8],
            "720" => vec![6, 3, 2, 1, 4, 7, 8, 9, 6, 3, 2, 1, 4, 7, 8],
            m if m.starts_with('[') => vec![6, 4, 6],
            m => m.bytes().map(|b| b - b'0').collect(),
        }
    };
    let press = |buttons: &str| -> Vec<Button> {
        let family = if buttons.starts_with('P') { [LP, MP, HP] } else { [LK, MK, HK] };
        Button::from_id(buttons).map_or_else(|| family[..buttons.len()].to_vec(), |b| vec![b])
    };
    let charges = |s: &Step| s.super_charge.is_some();
    let mut out = if steps.iter().any(charges) { vec![d(-60.0, 4)] } else { vec![] };
    let mut t = 0.0;
    for (i, step) in steps.iter().enumerate().filter(|(_, s)| s.verifiable) {
        let before = t;
        t += wait(i);
        let (motion, buttons) = match &step.loosely {
            Some(Loosely::Super(commands)) => (digits(&commands[0].0), press(&commands[0].1)),
            Some(Loosely::DriveRush) => (vec![5], vec![MP, MK]),
            Some(Loosely::DriveImpact) => (vec![5], vec![HP, HK]),
            Some(Loosely::Air { .. }) => {
                out.push(d(before + 0.5, 9));
                (digits(&step.motion), press(&step.buttons))
            }
            None if steps[i..].iter().any(charges) && matches!(step.motion.as_str(), "" | "5" | "2") => {
                (vec![if step.motion == "2" { 1 } else { 4 }], press(&step.buttons))
            }
            None => (digits(&step.motion), press(&step.buttons)),
        };
        let pace = ((t - before - 1.0) / motion.len() as f64).min(1.0);
        for (n, &dir) in motion.iter().enumerate() {
            out.push(d(t - pace * (motion.len() - n) as f64, dir));
        }
        out.push(p(t, *motion.last().unwrap_or(&5), &buttons));
    }
    out
}

#[test]
fn todo_combo_do_app_feito_certo_passa_inteiro() {
    let mut played = 0;
    for c in characters() {
        for combo in &c.combos {
            let steps = parse_combo_for(c, &combo.input);
            if steps.iter().any(|s| s.charge.is_some() && s.loosely.is_none()) {
                continue;
            }
            played += 1;
            let entries = perform(&c.id, &steps);
            let v = judge(&steps, &entries, None);
            assert!(v.success && v.finished.len() == 1, "{} {}: {:?}", combo.id, combo.input, v.steps);
            // sem o último golpe, nenhum combo fecha
            if v.hits > 1 {
                let last = entries.iter().rposition(|e| !e.press.is_empty()).unwrap_or(0);
                assert!(!judge(&steps, &entries[..last], None).success, "{} fechou antes do fim", combo.id);
            }
        }
    }
    assert!(played > 250, "só {played} combos simulados");
}

#[test]
fn todo_combo_do_app_tem_drive_e_super_conferidos() {
    for c in characters() {
        for step in c.combos.iter().flat_map(|combo| parse_combo_for(c, &combo.input)) {
            let mechanic = ["DR", "DRC", "DI", "SA1", "SA2", "SA3", "CA"].contains(&step.label.as_str());
            assert!(!mechanic || step.verifiable, "{}: {}", c.id, step.label);
        }
    }
}

#[test]
fn drive_impact_e_drive_rush_do_fim_sao_lidos_pelos_dois_botoes() {
    let di = parse_combo("5HP > DI");
    assert!(judge(&di, &[p(0.0, 5, &[HP]), p(20.0, 5, &[HP, HK])], None).success);
    assert_eq!(why(&judge(&di, &[p(0.0, 5, &[HP])], at(80.0))), "Faltou o Drive Impact");
    let dr = parse_combo("5HP > DR");
    assert!(judge(&dr, &[p(0.0, 5, &[HP]), p(20.0, 5, &[MP, MK])], None).success);
    assert_eq!(why(&judge(&dr, &[p(0.0, 5, &[HP])], at(80.0))), "Faltou o Drive Rush");
}

#[test]
fn a_carga_e_de_cada_golpe() {
    // segura por `hold`, solta e aperta `keep` depois
    let boom = |hold: f64, keep: f64, press: &[Button]| {
        vec![d(0.0, 4), d(hold, 5), d(hold + keep - 1.0, 6), p(hold + keep, 6, press)]
    };
    let flash = |hold: f64, press: &[Button]| vec![d(0.0, 2), d(hold, 8), p(hold + 2.0, 8, press)];
    let ok = |id: &str, input: &str, e: &[Entry]| judge(&combo(id, input), e, None).success;
    assert!(ok("guile", "[4]6P", &boom(45.0, 10.0, &[LP])));
    assert!(!ok("guile", "[4]6P", &boom(40.0, 5.0, &[LP])));
    assert!(!ok("guile", "[4]6P", &boom(50.0, 13.0, &[LP])));
    // a versão OD segura a carga por mais tempo
    assert!(ok("guile", "[4]6PP", &boom(50.0, 13.0, &[LP, MP])));
    // o Spinning Bird Kick da Chun-Li carrega em metade de um segundo
    assert!(ok("chun-li", "[2]8K", &flash(30.0, &[LK])));
    assert!(!ok("guile", "[2]8K", &flash(30.0, &[LK])));
    // sem valor conhecido: 40 e 15
    let boom_ok = |hold, keep| judge(&parse_combo("[4]6P"), &boom(hold, keep, &[LP]), None).success;
    assert!(boom_ok(40.0, 15.0) && !boom_ok(37.0, 5.0) && !boom_ok(50.0, 18.0));
    assert_eq!(
        why(&judge(&combo("guile", "[4]6P"), &boom(20.0, 5.0, &[LP]), None)),
        "Carga curta em ←: 20 de 45 frames."
    );
}

#[test]
fn a_tentativa_diz_quanto_andou_e_por_que_quebrou() {
    let steps = parse_combo("2MK > 236HP");
    let a = |e: &[Entry]| judge(&steps, e, None).finished[0];
    let wrong_motion = a(&[d(0.0, 2), p(1.0, 2, &[MK]), d(10.0, 6), p(12.0, 6, &[HP])]);
    assert_eq!((wrong_motion.hits, wrong_motion.broke, wrong_motion.closeness), (1, Some(Break::Motion), 2));
    let wrong_button = a(&[d(0.0, 2), p(1.0, 2, &[MK]), p(12.0, 5, &[LP])]);
    assert_eq!((wrong_button.hits, wrong_button.broke), (1, Some(Break::Button)));
    let good = a(&cancel(2, MK, 20.0, HP));
    assert_eq!((good.hits, good.broke, good.ended_at), (2, None, 21.0 * FRAME_MS));
}

#[test]
fn todo_motivo_cabe_na_janela_de_luta() {
    assert_eq!(short_reason("Tarde: 48f"), "Tarde: 48f");
    assert_eq!(short_reason("Faltou ↘ no movimento ↓↘→."), "Faltou ↘ no movimento ↓↘→");
    assert_eq!(short_reason("Giro incompleto: passe por todas as direções."), "Giro incompleto");
    assert_eq!(short_reason("Saiu a versão OD (LP+MP): aperte só HP."), "Saiu a versão OD (LP+MP)");
}
