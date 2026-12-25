//! Os parsers e o juiz do Tekken 8, do Strive, do Granblue, do 2XKO e do BlazBlue.
use sf6_core::data::content_for;
use sf6_core::input::bindings::{default_bindings_for, load_bindings_for, save_bindings};
use sf6_core::input::combo::{Link, Step};
use sf6_core::input::fight::judge_fight;
use sf6_core::input::judge::{Break, Cause, StepStatus, Verdict, judge};
use sf6_core::input::layout::Layout;
use sf6_core::input::log::FRAME_MS;
use sf6_core::input::recorder::Recorder;
use sf6_core::input::route::{Press, Stance};
use sf6_core::input::types::Button::{self, HK, HP, LK, LP, MK, MP};
use sf6_core::input::types::{Control, Entry, InputEvent};
use sf6_core::piece::pieces;

/// Um histórico montado à mão: direções e apertos no relógio dos frames.
#[derive(Default)]
struct Play {
    t: f64,
    dir: u8,
    entries: Vec<Entry>,
}

impl Play {
    fn new() -> Play {
        Play { t: 1000.0, dir: 5, entries: vec![] }
    }
    fn wait(mut self, frames: f64) -> Play {
        self.t += frames * FRAME_MS;
        self
    }
    fn dir(mut self, dir: u8) -> Play {
        self.dir = dir;
        self.entries.push(Entry { t: self.t, dir, press: vec![], ..Entry::default() });
        self
    }
    /// As direções, uma a cada 2 frames.
    fn dirs(self, dirs: &str) -> Play {
        dirs.bytes().fold(self, |p, d| p.wait(2.0).dir(d - b'0'))
    }
    fn press(mut self, press: &[Button]) -> Play {
        self.entries.push(Entry { t: self.t, dir: self.dir, press: press.to_vec(), ..Entry::default() });
        self
    }
}

fn tekken(input: &str) -> Vec<Step> {
    Layout::Tekken.parse_plain(input)
}
fn strive(input: &str) -> Vec<Step> {
    Layout::Strive.parse_plain(input)
}
fn granblue(input: &str) -> Vec<Step> {
    Layout::Granblue.parse_plain(input)
}
fn xko(input: &str) -> Vec<Step> {
    Layout::Xko.parse_plain(input)
}
fn bbcf(input: &str) -> Vec<Step> {
    Layout::Blazblue.parse_plain(input)
}
fn labels(steps: &[Step]) -> Vec<&str> {
    steps.iter().map(|s| s.label.as_str()).collect()
}
fn read(steps: &[Step], play: &Play) -> Verdict {
    judge(steps, &play.entries, Some(play.t + 100.0))
}
#[track_caller]
fn ok(steps: &[Step], play: &Play) {
    let v = read(steps, play);
    assert!(v.success, "{:?}: {:?}", labels(steps), v.steps);
}
#[track_caller]
fn fails(steps: &[Step], play: &Play, broke: Break) -> Cause {
    let v = read(steps, play);
    let a = v.finished.last().unwrap_or_else(|| panic!("nada terminou: {:?}", v.steps));
    assert_eq!(a.broke, Some(broke), "{:?}", v.causes);
    v.causes.last().cloned().flatten().unwrap()
}

/// Faz o passo do jeito que ele está escrito.
fn perform(step: &Step, play: Play) -> Play {
    let Some(need) = &step.need else { return play.wait(10.0) };
    let press = match &need.press {
        Press::Exactly(b) => b.clone(),
        Press::AnyOf(b) => b[..1].to_vec(),
        Press::With { main, any } => vec![*main, any[0]],
        Press::RomanCancel => vec![LP, LK, MP],
        Press::Together { buttons, .. } => buttons.clone(),
    };
    let mut play = play.wait(6.0);
    play = match need.stance {
        Stance::Instant => play.dirs("15"),
        Stance::Sidestep => play.dirs("85"),
        Stance::Running => play.dirs("6"),
        Stance::SuperJump => play.dirs("28"),
        _ => play.dirs("5"),
    };
    if let Some(&dir) = need.dirs.first() {
        play = play.dir(dir);
    }
    let motion = step.motion.replace("360", "63214789").replace("720", "6321478963214789");
    let motion: Vec<u8> = motion.bytes().filter(u8::is_ascii_digit).map(|d| d - b'0').collect();
    for (i, &d) in motion.iter().enumerate() {
        // dois toques na mesma direção passam pelo neutro
        if i > 0 && motion[i - 1] == d {
            play = play.dir(5).wait(1.0);
        }
        play = play.dir(d).wait(if i + 1 == motion.len() { 0.0 } else { 2.0 });
    }
    let mut play = play.press(&press);
    if need.hold {
        // segurado de verdade: solta depois do tempo de um toque
        play = play.wait(20.0);
        let up = play.t;
        play.entries.last_mut().unwrap().up = press.iter().map(|&b| (b, up)).collect();
    }
    play
}

#[test]
fn todo_combo_dos_outros_jogos_e_lido_e_da_para_acertar() {
    for (game, layout, total) in [
        ("tekken8", Layout::Tekken, 483),
        ("ggst", Layout::Strive, 369),
        ("gbvsr", Layout::Granblue, 463),
        ("2xko", Layout::Xko, 197),
        ("bbcf", Layout::Blazblue, 325),
    ] {
        let mut seen = 0;
        for c in content_for(game).characters() {
            for combo in &c.combos {
                let steps = layout.parse(c, &combo.input);
                let read = steps.iter().filter(|s| s.verifiable).count();
                assert!(read > 0, "{}: nada a conferir em {}", combo.id, combo.input);
                assert!(steps.iter().all(|s| s.verifiable == s.need.is_some() && !s.label.is_empty()));
                let mut play = Play::new();
                for s in &steps {
                    let window = s.need.as_ref().and_then(|n| n.exact);
                    play = perform(s, play);
                    // os poucos just frames medidos do aperto anterior têm teste próprio
                    if matches!(window, Some(sf6_core::input::route::Exact::After(Some(_)))) {
                        play.entries.clear();
                        break;
                    }
                }
                if !play.entries.is_empty() {
                    let v = judge(&steps, &play.entries, Some(play.t + 100.0));
                    assert!(v.success, "{}: {} {:?}", combo.id, combo.input, v);
                }
                seen += 1;
            }
        }
        assert_eq!(seen, total);
    }
}

#[test]
fn tekken_separa_a_sequencia_em_apertos() {
    let s = tekken("df+2 > b+4,3~F > ZEN.1 T! > f,F+3 > 1+2");
    assert_eq!(labels(&s), ["df+2", "b+4", "3", "F", "ZEN.1", "T!", "f,F+3", "1+2"]);
    assert_eq!(s[1].link, Link::Link);
    assert_eq!(s[2].link, Link::Chain);
    assert_eq!((s[3].verifiable, s[3].motion.as_str()), (false, "6"));
    assert!(!s[5].verifiable);
    assert_eq!(s[6].motion, "66");
    assert_eq!(labels(&tekken("uf+3+4~F~LFS.uf+4")), ["uf+3+4", "F", "LFS.uf+4"]);
    assert_eq!(labels(&tekken("f,n,d,DF+4 > ws1,2 > qcf+1+2,H.F")), ["f,n,d,DF+4", "ws1", "2", "qcf+1+2", "H.F"]);
    assert_eq!(labels(&tekken("f,hcf+1 > b,f+2,1,d+2")), ["f,hcf+1", "b,f+2", "1", "d+2"]);
    assert_eq!(tekken("CD.df+1")[0].motion, "6523");
    assert_eq!((tekken("DF~CD.2")[0].motion.as_str(), labels(&tekken("DSS.f:3"))), ("6523", vec!["DSS.f:3"]));
    ok(&tekken("CD.1"), &Play::new().dirs("236").press(&[LP]));
    fails(&tekken("f,n,d,df+1"), &Play::new().dirs("236").press(&[LP]), Break::Motion);
}

#[test]
fn tekken_confere_o_botao_exato_e_a_direcao() {
    let s = tekken("df+2 > 1,2");
    let good = || Play::new().dirs("3").press(&[MP]).wait(5.0).dir(5).wait(30.0).press(&[LP]);
    ok(&s, &good().wait(14.0).press(&[MP]));
    // 1+2 é outro golpe
    let v = fails(&s, &good().wait(14.0).press(&[LP, MP]), Break::Button);
    assert_eq!(v.to_string(), "Botão errado: esperado 2, veio 1+2.");
    // d+2 não é df+2
    let v = fails(&s, &Play::new().dirs("2").press(&[MP]), Break::Motion);
    assert!(matches!(v, Cause::Direction { got: 2, .. }), "{v:?}");
    // agachado, o 1 vira outro golpe
    let down = Play::new().dirs("3").press(&[MP]).wait(30.0).dir(2).wait(3.0).press(&[LP]);
    assert_eq!(fails(&s, &down, Break::Motion), Cause::Standing { held: '2' });
}

#[test]
fn electric_pede_o_soco_no_mesmo_frame_do_df() {
    let s = tekken("EWGF");
    ok(&s, &Play::new().dirs("6523").press(&[MP]));
    // o jogo também aceita f,n,df
    ok(&s, &Play::new().dirs("653").press(&[MP]));
    // o soco um instante antes do df ainda é o mesmo frame
    ok(&s, &Play::new().dirs("652").wait(2.0).press(&[MP]).wait(0.5).dir(3));
    let late = Play::new().dirs("6523").wait(4.0).press(&[MP]);
    let why = fails(&s, &late, Break::Late);
    assert_eq!(why.to_string(), "Just frame: saiu 4f tarde");
    // o Wind God Fist comum não pede o frame exato
    ok(&tekken("f,n,d,df+2"), &late);
    let no_neutral = Play::new().dirs("623").press(&[MP]);
    assert!(matches!(fails(&s, &no_neutral, Break::Motion), Cause::Motion { .. }));
}

#[test]
fn just_frame_entre_botoes_usa_a_janela_da_wiki() {
    let s = tekken("OTG.d+4:1");
    let at = |n: f64| Play::new().dirs("2").press(&[MK]).wait(1.0).dir(5).wait(n - 1.0).press(&[LP]);
    ok(&s, &at(16.0));
    assert_eq!(fails(&s, &at(8.0), Break::Early), Cause::JustFrame { off: -7 });
    assert_eq!(fails(&s, &at(24.0), Break::Late), Cause::JustFrame { off: 6 });
    // no meio de um combo o golpe pode ter ficado no buffer: o app só avisa
    let s = tekken("1 > OTG.d+4:1");
    let at = |n: f64| {
        let open = Play::new().press(&[LP]).wait(20.0).dir(2).press(&[MK]);
        open.wait(1.0).dir(5).wait(n - 1.0).press(&[LP])
    };
    assert!(read(&s, &at(24.0)).finished[0].edge.is_some());
    fails(&s, &at(40.0), Break::Late);
    // sem número que dê para medir, sai certo com um aviso
    let s = tekken("3,4:4");
    let v = read(&s, &Play::new().press(&[LK]).wait(12.0).press(&[MK]).wait(15.0).press(&[MK]));
    assert!(v.success && v.steps[2].hint.unwrap().starts_with("Just frame"));
    assert_eq!(v.finished[0].edge, None);
}

#[test]
fn just_frame_de_direcao_conta_do_toque_ate_o_botao() {
    let s = tekken("f:b+2");
    ok(&s, &Play::new().dir(6).wait(2.0).dir(5).wait(1.0).dir(4).press(&[MP]));
    let slow = Play::new().dir(6).wait(6.0).dir(5).wait(6.0).dir(4).press(&[MP]);
    assert!(matches!(fails(&s, &slow, Break::Late), Cause::JustFrame { .. }));
}

#[test]
fn levantando_correndo_e_passo_lateral() {
    let after = |dirs: &str| Play::new().press(&[LP]).wait(20.0).dirs(dirs);
    ok(&tekken("1 > iws2"), &after("15").press(&[MP]));
    fails(&tekken("1 > iws2"), &after("5").press(&[MP]), Break::Motion);
    assert_eq!(fails(&tekken("1 > ws2"), &after("2").press(&[MP]), Break::Motion), Cause::Standing { held: '2' });
    ok(&tekken("1 > wr3"), &after("65656").press(&[LK]));
    fails(&tekken("1 > wr3"), &after("65").press(&[LK]), Break::Motion);
    ok(&tekken("1 > ss2"), &after("85").press(&[MP]));
    fails(&tekken("1 > ss2"), &after("6").press(&[MP]), Break::Motion);
}

#[test]
fn heat_e_rage_art_saem_pelos_atalhos() {
    let l = Layout::Tekken;
    ok(&tekken("1 > HB!"), &Play::new().press(&[LP]).wait(20.0).press(l.presses(Control::Parry)));
    ok(&tekken("1 > R.df+1+2"), &Play::new().press(&[LP]).wait(20.0).press(l.presses(Control::Impact)));
    ok(&tekken("1 > R.df+1+2"), &Play::new().press(&[LP]).wait(20.0).dir(3).press(&[LP, MP]));
    ok(&tekken("1+2"), &Play::new().press(l.presses(Control::HP)));
}

#[test]
fn strive_separa_gatling_corrida_e_repeticao() {
    let s = strive("c.S > 5HH > 665H, 236[P] ~ 6S > 66RRC > dl.f.SS > 5[D]8");
    assert_eq!(labels(&s), ["c.S", "5H", "H", "66", "5H", "236[P]", "6S", "66RRC", "dl.f.S", "S", "5[D]", "8"]);
    assert_eq!((s[1].link, s[2].link, s[5].link), (Link::Cancel, Link::Chain, Link::Link));
    assert_eq!(s[7].buttons, "RC");
    assert!(!s[3].verifiable && !s[11].verifiable);
    assert_eq!(labels(&strive("dc~dl. 5H")), ["dc", "dl.5H"]);
}

#[test]
fn strive_le_gatling_especial_e_overdrive() {
    let s = strive("c.S > 5H > 236S");
    let open = || Play::new().press(&[MP]).wait(12.0).press(&[HP]).wait(12.0);
    ok(&s, &open().dirs("236").press(&[MP]));
    let v = fails(&s, &open().dirs("26").press(&[MP]), Break::Motion);
    assert_eq!(v, Cause::Motion { missing: "3".into(), motion: "236".into() });
    let v = fails(&s, &open().dirs("236").press(&[HP]), Break::Button);
    assert_eq!(v.to_string(), "Botão errado: esperado S, veio H.");
    ok(&strive("632146H"), &Play::new().dirs("632146").press(&[HP]));
    ok(&strive("632146H"), &Play::new().dirs("6246").press(&[HP]));
    // 6H é outro golpe; andar para a frente no c.S, não
    fails(&strive("5H"), &Play::new().dir(6).press(&[HP]), Break::Motion);
    ok(&strive("c.S"), &Play::new().dir(6).press(&[MP]));
}

#[test]
fn carga_do_strive_pede_so_a_ordem() {
    let s = strive("[4]6S");
    ok(&s, &Play::new().dir(4).wait(40.0).dir(6).press(&[MP]));
    assert_eq!(fails(&s, &Play::new().dir(6).press(&[MP]), Break::Motion), Cause::NoCharge { hold: '4', again: false });
}

#[test]
fn roman_cancel_sao_tres_ataques_sem_o_dust() {
    let s = strive("5H > RRC > 5K");
    let open = || Play::new().press(&[HP]).wait(15.0);
    for press in [[LP, LK, MP], [LK, MP, HP], [LP, MP, HP]] {
        ok(&s, &open().press(&press).wait(30.0).press(&[LK]));
    }
    // os três com 40 ms entre o primeiro e o último
    ok(&s, &open().press(&[LP, LK]).wait(2.4).press(&[MP]).wait(30.0).press(&[LK]));
    // enquanto o terceiro botão ainda pode chegar, nada está errado
    let half = open().press(&[LP, LK]);
    let v = judge(&s, &half.entries, Some(half.t + 40.0));
    assert!(!v.done && v.finished.is_empty());
    let v = fails(&s, &open().press(&[LP, LK, HK]).wait(10.0), Break::Button);
    assert_eq!(v.to_string(), "Botão errado: esperado três botões juntos, sem o D, veio P+K+D.");
    // o Roman Cancel não é golpe
    let v = read(&s, &open().press(&[LP, LK, MP]).wait(30.0).press(&[LK]));
    assert_eq!(v.hits, 2);
}

#[test]
fn o_golpe_que_nao_vem_e_o_recomeco() {
    let s = strive("5K > 2D");
    let open = Play::new().press(&[LK]);
    assert!(!judge(&s, &open.entries, Some(open.t + 900.0)).done);
    let v = judge(&s, &open.entries, Some(open.t + 5000.0));
    assert_eq!((v.done, v.causes[0].clone()), (true, Some(Cause::NeverCame)));
    // depois de um movimento que o app não vê, o que não serve é ignorado
    let s = strive("5K > jc > j.H");
    ok(&s, &Play::new().press(&[LK]).wait(20.0).press(&[LP]).wait(10.0).press(&[HP]));
    // mas quem recomeça já está na tentativa seguinte
    let v = read(&s, &Play::new().press(&[LK]).wait(20.0).press(&[LK]));
    assert_eq!((v.done, v.finished.len()), (false, 1));
    assert_eq!(v.steps[1].status, StepStatus::Skip);
}

#[test]
fn a_luta_descobre_o_lado_no_tekken_e_no_strive() {
    let s = strive("5K > 236S");
    let left = Play::new().press(&[LK]).wait(12.0).dirs("214").press(&[MP]);
    let fight = judge_fight(&s, &left.entries, Some(left.t + 100.0));
    assert!(fight.attempts[0].attempt.success);
    assert_eq!(fight.attempts[0].side, Some(sf6_core::session::Side::P2));
    let s = tekken("df+2 > f,F+3");
    let left = Play::new().dir(1).press(&[MP]).wait(20.0).dirs("5454").press(&[LK]);
    assert!(judge_fight(&s, &left.entries, Some(left.t + 100.0)).attempts[0].attempt.success);
}

#[test]
fn trechos_comecam_no_golpe_e_nao_no_meio_da_sequencia() {
    let s = tekken("df+2 > 1,2,3");
    assert_eq!(pieces(&s), [(0, 1), (1, 2), (1, 3)]);
}

#[test]
fn cada_jogo_tem_os_proprios_nomes_e_teclas() {
    assert_eq!(Layout::Tekken.names(&[MK, LP]), "1+4");
    assert_eq!(Layout::Strive.names(&[MP, LP, LK]), "P+K+S");
    assert_eq!(Layout::Tekken.dir(3), "df");
    assert_eq!(Layout::Granblue.names(&[HP, MP]), "M+H");
    let keys = [Layout::Sf6, Layout::Tekken, Layout::Strive, Layout::Granblue, Layout::Xko, Layout::Blazblue]
        .map(Layout::bindings_key);
    assert!(keys.iter().enumerate().all(|(i, k)| !keys[..i].contains(k)));
    for layout in [Layout::Tekken, Layout::Strive, Layout::Granblue, Layout::Xko, Layout::Blazblue] {
        let b = default_bindings_for(layout);
        assert_eq!(load_bindings_for(layout, None), b);
        assert_eq!(load_bindings_for(layout, Some(&save_bindings(&b))), b);
        // nenhuma tecla ou botão em dois controles, e nada ligado ao que a tela não mostra
        let all: Vec<_> = sf6_core::input::bindings::CONTROLS.iter().flat_map(|&c| b.get(c)).collect();
        assert!(all.iter().enumerate().all(|(i, x)| !all[..i].contains(x)), "{layout:?}");
        for c in sf6_core::input::bindings::CONTROLS {
            assert!(layout.controls().contains(&c) || b.get(c).is_empty(), "{layout:?} {c:?}");
        }
    }
}

#[test]
fn o_gravador_segue_os_botoes_do_jogo() {
    let mut r = Recorder::new(true);
    r.set_layout(Layout::Tekken);
    r.feed(&InputEvent { t: 1.0, control: Control::Parry, down: true });
    assert_eq!(r.entries()[0].press, [MP, LK]);
}

#[test]
fn entradas_estranhas_nao_derrubam_o_parser() {
    for text in [
        "",
        ">",
        "~~~",
        ":::",
        "+",
        "[",
        "]",
        "[[H]]",
        "f,",
        "H.",
        "j.",
        "dl.",
        "ç > é",
        "1+2+3+4:~,1",
        "66",
        "]S1[",
        "+M",
        "{",
        "j.sj",
    ] {
        let _ = (tekken(text), strive(text), granblue(text), xko(text));
        let play = Play::new().dir(3).press(&[LP]).wait(3.0).press(&[MP]);
        for steps in [tekken(text), strive(text), granblue(text), xko(text)] {
            let _ = judge(&steps, &play.entries, Some(play.t + 9000.0));
        }
    }
}

/// Os passos de um combo no jeito de um lutador do Granblue.
fn de(fighter: &str, input: &str) -> Vec<Step> {
    sf6_core::input::granblue::parse(Some(fighter), input)
}

#[test]
fn granblue_separa_o_triple_attack_a_corrida_e_o_raging_strike() {
    let s = granblue("c.L, c.HHH > 236H, 66H > RS~RC, c.MMM > 236236H");
    assert_eq!(labels(&s), ["c.L", "c.H", "H", "H", "236H", "66", "H", "RS", "RC", "c.M", "M", "M", "236236H"]);
    assert_eq!(s[2].need.as_ref().unwrap().press, Press::AnyOf(vec![LP, MP, HP]));
    // fora do Triple Attack, repetir é o próprio botão
    assert_eq!(granblue("5UU")[1].need.as_ref().unwrap().press, Press::Exactly(vec![LK]));
    assert_eq!(granblue("RS")[0].buttons, "M+H");
}

#[test]
fn granblue_aceita_o_comando_tecnico_e_o_simples() {
    let s = de("lancelot", "c.HHH > 214H");
    let abre = || Play::new().press(&[HP]).wait(12.0).press(&[LP]).wait(12.0).press(&[MP]).wait(12.0);
    ok(&s, &abre().dirs("214").press(&[HP]));
    ok(&s, &abre().dir(4).press(&[MK, HP]));
    // a direção certa do comando simples muda com o lutador
    let why = fails(&s, &abre().dir(2).press(&[MK, HP]), Break::Motion);
    assert_eq!(why, Cause::Direction { expected: "4".into(), got: 2 });
    ok(&de("gran", "c.HHH > 214H"), &abre().dir(2).press(&[MK, HP]));
    // Skill sozinho é a versão L, e não a H
    fails(&s, &abre().dir(4).press(&[MK]), Break::Button);
    ok(&de("lancelot", "214L"), &Play::new().dir(4).press(&[MK]));
}

#[test]
fn granblue_skybound_art_giro_e_golpe_no_ar() {
    ok(&granblue("236236H"), &Play::new().press(&[MK, HK]));
    ok(&granblue("236236U"), &Play::new().press(&[MK, LK, HK]));
    ok(&granblue("236236H"), &Play::new().dirs("236236").press(&[HP]));
    fails(&granblue("236236H"), &Play::new().dirs("236").press(&[HP]), Break::Motion);
    ok(&de("ladiva", "360H"), &Play::new().dirs("63214789").press(&[HP]));
    ok(&de("ladiva", "360H"), &Play::new().press(&[MK, HP]));
    assert_eq!(fails(&de("ladiva", "360H"), &Play::new().dirs("632").press(&[HP]), Break::Motion), Cause::Spin);
    ok(&de("anre", "j.214H"), &Play::new().dir(9).press(&[MK, HP]));
}

#[test]
fn raging_strike_em_dois_frames_e_um_aperto_so() {
    let mut r = Recorder::new(true);
    r.set_layout(Layout::Granblue);
    r.feed(&InputEvent { t: 1000.0, control: Control::MP, down: true });
    r.feed(&InputEvent { t: 1012.0, control: Control::HP, down: true });
    let v = judge(&granblue("RS"), r.entries(), Some(1200.0));
    assert!(v.success, "{:?}", r.entries());
}

#[test]
fn granblue_sabe_o_que_o_combo_gasta() {
    use sf6_core::data::Resource;
    use sf6_core::input::granblue::resource;
    for (input, gasta) in [
        ("c.HHH > 214M", Resource::Nenhum),
        ("5U, 2U > j.U", Resource::Nenhum),
        ("c.HHH > 632146H", Resource::Nenhum),
        ("c.HHH > 214U", Resource::Skybound),
        ("c.HHH > 236236H", Resource::Skybound),
        ("c.HHH > RS, 236236H", Resource::Bravery),
    ] {
        assert_eq!(resource(input), gasta, "{input}");
    }
}

#[test]
fn direcao_errada_no_comando_simples_diz_qual_era() {
    let texto = |s: &[Step], dir: u8| fails(s, &Play::new().dir(dir).press(&[MK, HP]), Break::Motion).to_string();
    assert_eq!(texto(&de("gran", "214H"), 6), "Direção errada: esperado ↓ ou ←, veio →.");
    assert_eq!(texto(&de("gran", "236H"), 6), "Direção errada: esperado •, veio →.");
}

#[test]
fn xko_le_continuacoes_corrida_supers_e_agarrao() {
    let s = xko("5L > 5M > 2S1~5M, 66M > 9jc > j.H > j.S1~S1 > Super1, OTG Ultimate");
    assert_eq!(
        labels(&s),
        ["5L", "5M", "2S1", "5M", "66", "M", "9jc", "j.H", "j.S1", "S1", "Super1", "OTG", "Ultimate"]
    );
    assert_eq!(s[3].link, Link::Chain);
    let unread: Vec<_> = s.iter().filter(|s| !s.verifiable).map(|s| s.label.as_str()).collect();
    assert_eq!(unread, ["66", "9jc", "OTG"]);
    assert_eq!(xko("4Throw")[0].buttons, "M+H");
    assert_eq!(xko("M+H")[0].need.as_ref().unwrap().press, Press::Exactly(vec![MP, HP]));
    assert_eq!(labels(&xko("2[S1]~M")), ["2[S1]", "M"]);
}

#[test]
fn super_do_2xko_vale_com_qualquer_botao_de_ataque() {
    let s = xko("Super1");
    for b in [LP, MP, HP] {
        ok(&s, &Play::new().press(&[LK, b]));
    }
    // sozinho é outro golpe, e com o outro especial é o Ultimate
    for press in [&[LK][..], &[LK, MK], &[MK, LP]] {
        assert!(!read(&s, &Play::new().press(press)).success, "{press:?}");
    }
    ok(&xko("Super2"), &Play::new().press(&[MK, HP]));
    ok(&xko("Ultimate"), &Play::new().press(&[MK, LK]));
    let why = fails(&xko("5M > Super1"), &Play::new().press(&[MP]).wait(12.0).press(&[LK]), Break::Button);
    assert_eq!(why.to_string(), "Botão errado: esperado S1 com L, M ou H, veio S1.");
}

#[test]
fn botao_segurado_recusa_o_toque_curto() {
    let grava = |solta: Option<f64>| {
        let mut r = Recorder::new(true);
        r.set_layout(Layout::Xko);
        r.feed(&InputEvent { t: 1000.0, control: Control::HP, down: true });
        if let Some(t) = solta {
            r.feed(&InputEvent { t, control: Control::HP, down: false });
        }
        r.entries().to_vec()
    };
    let s = xko("5[H]");
    let v = judge(&s, &grava(Some(1060.0)), Some(1200.0));
    assert_eq!(v.causes.last().cloned().flatten(), Some(Cause::Tapped));
    assert!(judge(&s, &grava(Some(1400.0)), Some(1500.0)).success);
    // ainda segurado: espera o tempo de um toque antes de dizer que valeu
    assert!(!judge(&s, &grava(None), Some(1060.0)).done);
    assert!(judge(&s, &grava(None), Some(1400.0)).success);
    // soltar no meio é de propósito, e no golpe comum não importa
    assert!(judge(&xko("5{H}"), &grava(Some(1060.0)), Some(1200.0)).success);
    assert!(judge(&xko("5H"), &grava(Some(1060.0)), Some(1200.0)).success);
}

#[test]
fn super_pulo_pede_baixo_e_cima() {
    let s = xko("5H > sj > j.H");
    let abre = || Play::new().press(&[HP]).wait(12.0);
    ok(&s, &abre().dirs("29").wait(10.0).press(&[HP]));
    // depois de um movimento que o app não vê, ele espera até o fim do tempo pelo golpe certo
    let play = abre().dirs("9").wait(10.0).press(&[HP]);
    let why = judge(&s, &play.entries, Some(play.t + 9000.0)).causes.last().cloned().flatten().unwrap();
    assert!(why.to_string().contains("super pulo"), "{why}");
    // o pulo comum não é conferido
    ok(&xko("2H > 9jc > j.H"), &Play::new().dir(2).press(&[HP]).wait(12.0).press(&[HP]));
}

#[test]
fn no_2xko_a_direcao_escolhe_o_golpe() {
    ok(&xko("6S1"), &Play::new().dir(6).press(&[LK]));
    assert_eq!(
        fails(&xko("6S1"), &Play::new().press(&[LK]), Break::Motion),
        Cause::Direction { expected: "6".into(), got: 5 }
    );
    assert_eq!(fails(&xko("5M"), &Play::new().dir(2).press(&[MP]), Break::Motion), Cause::Standing { held: '2' });
    // no ar, a direção do pulo ainda está segurada
    ok(&xko("j.6S2"), &Play::new().dir(9).press(&[MK]));
    ok(&xko("j.H"), &Play::new().dir(9).press(&[HP]));
    fails(&xko("j.2H"), &Play::new().dir(9).press(&[HP]), Break::Motion);
}

#[test]
fn xko_sabe_quantas_barras_o_combo_gasta() {
    use sf6_core::data::Resource;
    use sf6_core::input::xko::resource;
    for (input, gasta) in [
        ("5M > 2H > 9jc > j.S1", Resource::Nenhum),
        ("5M > Super1", Resource::Bar1),
        ("5M > Super1 > dl.Super2", Resource::Bar2),
        ("5M > Ultimate", Resource::Bar3),
        ("5M > Super1, Ultimate", Resource::Bar3),
    ] {
        assert_eq!(resource(input), gasta, "{input}");
    }
}

#[test]
fn bbcf_le_sequencias_cancelamentos_e_botoes_juntos() {
    let s =
        bbcf("CH 5B > 5C > 214A~214D, 665C > hjc > j.C > jc > j.D > tk.236B > RC > CT, OD > j.Throw, 236[A]~]A[ > 5CC");
    assert_eq!(
        labels(&s),
        [
            "CH", "5B", "5C", "214A", "214D", "66", "5C", "hjc", "j.C", "jc", "j.D", "tk.236B", "RC", "CT", "OD",
            "j.Throw", "236[A]", "]A[", "5C", "C"
        ]
    );
    assert_eq!((s[4].link, s[19].link), (Link::Chain, Link::Chain));
    let unread: Vec<_> = s.iter().filter(|s| !s.verifiable).map(|s| s.label.as_str()).collect();
    assert_eq!(unread, ["CH", "66", "hjc", "jc", "]A["]);
    assert_eq!((s[13].buttons.as_str(), s[15].buttons.as_str()), ("A+B", "B+C"));
    // o par escrito por extenso é o mesmo aperto
    assert_eq!(bbcf("B+C")[0].need.as_ref().unwrap().press, Press::Exactly(vec![MP, HP]));
}

#[test]
fn rapid_cancel_pede_os_tres_botoes_quase_juntos() {
    let s = bbcf("5B > RC");
    let abre = || Play::new().press(&[MP]).wait(12.0);
    ok(&s, &abre().press(&[LP, MP, HP]));
    ok(&s, &abre().press(&[LP]).wait(2.0).press(&[MP, HP]));
    // com mais de 3 frames entre eles, o jogo não junta
    fails(&s, &abre().press(&[LP]).wait(8.0).press(&[MP, HP]).wait(20.0), Break::Button);
    // os quatro são o Overdrive, mesmo com o D um pouco depois
    let why = fails(&s, &abre().press(&[LP, MP, HP, LK]), Break::Button);
    assert_eq!(why.to_string(), "Botão errado: esperado A+B+C, veio A+B+C+D.");
    assert!(!read(&s, &abre().press(&[LP, MP, HP]).wait(2.0).press(&[LK])).success);
}

#[test]
fn overdrive_aceita_os_botoes_segurados_um_a_um() {
    let abre = || Play::new().press(&[MP]).wait(12.0);
    let s = bbcf("5B > OD");
    ok(&s, &abre().press(&[LP, MP, HP, LK]));
    ok(&s, &abre().press(&[LP]).wait(6.0).press(&[MP]).wait(6.0).press(&[HP]).wait(6.0).press(&[LK]));
    // o Exceed Accel não tem esse atalho
    assert!(!read(&bbcf("5B > EA"), &abre().press(&[LP]).wait(12.0).press(&[MP, HP, LK])).success);

    // o C do golpe anterior ainda segurado conta; já solto, não
    let grava = |solta: bool| {
        let mut r = Recorder::new(true);
        r.set_layout(Layout::Blazblue);
        let mut tecla = |t: f64, control: Control, down: bool| r.feed(&InputEvent { t, control, down });
        tecla(1000.0, Control::HP, true);
        if solta {
            tecla(1100.0, Control::HP, false);
        }
        for c in [Control::LP, Control::MP, Control::LK] {
            tecla(1300.0, c, true);
        }
        r.entries().to_vec()
    };
    let s = bbcf("5C > OD");
    assert!(judge(&s, &grava(false), Some(1400.0)).success);
    assert!(!judge(&s, &grava(true), Some(3000.0)).success);
}

#[test]
fn no_bbcf_a_direcao_escolhe_o_golpe() {
    let ragna = |input| Layout::Blazblue.parse(content_for("bbcf").get_character("ragna").unwrap(), input);
    let tager = |input| Layout::Blazblue.parse(content_for("bbcf").get_character("tager").unwrap(), input);
    ok(&bbcf("6B"), &Play::new().dir(6).press(&[MP]));
    assert_eq!(fails(&bbcf("5B"), &Play::new().dir(6).press(&[MP]), Break::Motion), Cause::Standing { held: '6' });
    assert_eq!(
        fails(&bbcf("2C"), &Play::new().dir(3).press(&[HP]), Break::Motion),
        Cause::Direction { expected: "2".into(), got: 3 }
    );
    // com o D depende do lutador: o Ragna tem 6D, o Tager não
    fails(&ragna("5D"), &Play::new().dir(6).press(&[LK]), Break::Motion);
    ok(&tager("5D"), &Play::new().dir(6).press(&[LK]));
    // no ar, a direção do pulo ainda está segurada
    ok(&bbcf("j.C"), &Play::new().dir(9).press(&[HP]));
    fails(&bbcf("j.2C"), &Play::new().dir(9).press(&[HP]), Break::Motion);
}

#[test]
fn movimentos_do_bbcf_seguem_a_folga_do_jogo() {
    let faz = |dirs: &str, b: Button| Play::new().dirs(dirs).press(&[b]);
    // a meia-lua não perdoa direção perdida; a que volta ao começo perdoa uma do meio
    ok(&bbcf("63214C"), &faz("63214", HP));
    fails(&bbcf("63214C"), &faz("6324", HP), Break::Motion);
    fails(&bbcf("63214C"), &faz("6214", HP), Break::Motion);
    ok(&bbcf("632146D"), &faz("63246", LK));
    // logo depois do chão: o movimento e depois ↗
    ok(&bbcf("tk.236B"), &faz("2369", MP));
    let s = bbcf("2C > hjc > j.C");
    let abre = || Play::new().dir(2).press(&[HP]).wait(12.0);
    ok(&s, &abre().dirs("29").wait(10.0).press(&[HP]));
}

#[test]
fn bbcf_tem_o_crush_trigger_carregado() {
    let s = bbcf("22C > [CT] > 6D");
    assert_eq!(labels(&s), ["22C", "[CT]", "6D"]);
    let need = |i: usize| s[i].need.as_ref().unwrap();
    assert!(need(1).hold && !need(2).hold);
    assert_eq!(need(1).press, Press::Exactly(vec![Button::LP, Button::MP]));
}

#[test]
fn bbcf_sabe_o_que_o_combo_gasta() {
    use sf6_core::data::Resource;
    use sf6_core::input::blazblue::resource;
    let quem = |id: &str| content_for("bbcf").get_character(id);
    for (id, input, gasta) in [
        ("ragna", "5B > 5C > 214A~214D", Resource::Nenhum),
        ("ragna", "5B > RC > 5C", Resource::Heat),
        ("ragna", "5B > CT", Resource::Heat),
        ("ragna", "5B > 5C > 632146D", Resource::Heat),
        ("ragna", "5B > OD > 632146D", Resource::Overdrive),
        // o 236D da Mai é um Distortion Drive, o do Ragna não
        ("mai", "5B > 236D", Resource::Heat),
        ("ragna", "5B > 236D", Resource::Nenhum),
        ("jin", "5B > 623C", Resource::Nenhum),
        ("jin", "5B > 623D", Resource::Heat),
        ("jin", "22C~D", Resource::Heat),
        ("hakumen", "2B > 214A", Resource::Heat),
        ("hakumen", "66 > 2B > 5C", Resource::Nenhum),
    ] {
        assert_eq!(resource(quem(id), input), gasta, "{id}: {input}");
    }
    // sem lutador, vale o tamanho do comando
    assert_eq!(resource(None, "5B > 632146D"), Resource::Heat);
    // o Crush Trigger carregado também gasta, e o super que sai de um especial não vira o próprio especial
    assert_eq!(resource(quem("ragna"), "5B > [CT] > 6D"), Resource::Heat);
    assert_eq!(resource(quem("hazama"), "Throw > 214D~C"), Resource::Nenhum);
    assert_eq!(resource(quem("hazama"), "5B > 214D~632146D"), Resource::Heat);
}
