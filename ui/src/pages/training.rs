use std::collections::BTreeSet;
use std::rc::Rc;
use std::time::Duration;

use leptos::html;
use leptos::prelude::*;
use sf6_core::confirm::{Outcome, Round, Score, decision, review, signal_after, time_to_decide};
use sf6_core::data::{Character, Combo, Situation, characters, situation_label};
use sf6_core::filters::{by_difficulty, ladder, ladder_neighbors};
use sf6_core::history::{Pace, Tempo, pace, simulated, timed};
use sf6_core::hud::Mode;
use sf6_core::input::bindings::{
    BINDINGS_KEY, Binding, Bindings, CONTROLS, binding_label, binding_owners, default_bindings, load_bindings,
    save_bindings, set_binding,
};
use sf6_core::input::combo::{parse_combo, parse_combo_for};
use sf6_core::input::direction::{SOCD_KEY, SocdMode};
use sf6_core::input::fight::judge_fight;
use sf6_core::input::judge::{Break, StepStatus, judge, short_reason};
use sf6_core::input::log::{FRAME_MS, frames};
use sf6_core::input::recorder::{Recorder, SIMULTANEOUS_MS};
use sf6_core::input::types::{Control, Entry, InputEvent};
use sf6_core::mix::{MIN_COMBOS, Mix, draw, known};
use sf6_core::piece::{self, Piece, around, cut, pieces};
use sf6_core::rhythm::{Source, rhythm};
use sf6_core::session::{Session, Side, Tally};
use sf6_core::tones::Tone;

use crate::arcade_audio;
use crate::components::character_options::CharacterOptions;
use crate::components::compact_button::{Compact, CompactButton, CompactHud, CompactLook, HudButton};
use crate::components::confirm_panel::ConfirmPanel;
use crate::components::icon::{Icon, IconName, Tick};
use crate::components::input_log::InputLog;
use crate::components::input_string::InputString;
use crate::components::ladder_nav::LadderNav;
use crate::components::live_input::LiveInput;
use crate::components::notes::NotesButton;
use crate::components::practice_history::PracticeHistory;
use crate::components::rhythm_strip::RhythmStrip;
use crate::components::rolling_number::RollingNumber;
use crate::components::setup_guide::SetupGuide;
use crate::components::step_accuracy_chart::{Drill, StepAccuracyChart};
use crate::components::training_hud::HudSteps;
use crate::components::versus_bar::{GOAL, SIDE_GOAL, VersusBar};
use crate::idle::Idle;
use crate::input::{now, use_inputs};
use crate::state::{Drawer, InView, today, use_app};
use crate::storage;

const TICK_MS: u64 = 150;
/// Quando o último aperto já pode ser julgado: passada a espera por um segundo botão.
const SETTLE_MS: u64 = SIMULTANEOUS_MS as u64 + 4;

const DRILLS: [(&str, &str, &str); 7] = [
    ("qcf", "Meia-lua para frente (236P)", "236P"),
    ("dp", "Shoryuken / DP (623P)", "623P"),
    ("qcb", "Meia-lua para trás (214K)", "214K"),
    ("charge-bf", "Carga trás → frente ([4]6P)", "[4]6P"),
    ("charge-du", "Carga baixo → cima ([2]8K)", "[2]8K"),
    ("dd", "Baixo, baixo (22P)", "22P"),
    ("spd", "Giro 360° (360P)", "360P"),
];

/// Quanto tempo o aviso da calibração (com o "Desfazer") fica na tela.
const NOTICE_MS: u64 = 10_000;

/// Quanto tempo o resultado de um combo fica aceso durante a luta.
const FLASH_MS: u64 = 2_000;
/// Até quantas letras o motivo do erro cabe inteiro na janela compacta de Treino.
const LINE_CHARS: usize = 62;
/// Respiro entre pedir o ritmo e o primeiro clique.
const LEAD_MS: f64 = 300.0;
/// Quanto cada passo fica aceso com o clique dele.
const LIT_MS: f64 = 160.0;
/// Nos combos misturados, o tempo para ver o resultado antes de o combo trocar.
const SWAP_MS: u64 = 900;

/// O que se treina.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Combos,
    Drills,
    /// Terminar no acerto e segurar na defesa.
    Confirm,
}

/// O que acabou de acontecer na luta.
#[derive(Clone, PartialEq)]
struct Flash {
    id: u32,
    success: bool,
    text: String,
}

/// Aviso da calibração, com as ligações de antes para o "Desfazer".
#[derive(Clone)]
struct Notice {
    id: u32,
    text: String,
    undo: Bindings,
}

/// "Baixo e Cima": nomes dos controles numa frase.
fn names(list: &[Control]) -> String {
    list.iter().map(|c| control_label(*c)).collect::<Vec<_>>().join(" e ")
}

fn with_combos() -> impl Iterator<Item = &'static Character> {
    characters().iter().filter(|c| !c.combos.is_empty())
}

fn character(id: &str) -> &'static Character {
    with_combos().find(|c| c.id == id).or_else(|| with_combos().next()).expect("há personagens com combos")
}

fn combo_of(ch: &'static Character, id: &str) -> &'static Combo {
    ch.combos.iter().find(|c| c.id == id).unwrap_or(by_difficulty(&ch.combos)[0])
}

fn find_combo(id: Option<&str>) -> (String, String) {
    for c in with_combos() {
        if let Some(combo) = c.combos.iter().find(|x| Some(x.id.as_str()) == id) {
            return (c.id.clone(), combo.id.clone());
        }
    }
    let first = character("");
    (first.id.clone(), by_difficulty(&first.combos)[0].id.clone())
}

fn control_label(c: Control) -> &'static str {
    match c {
        Control::Up => "Cima",
        Control::Down => "Baixo",
        Control::Left => "Esquerda",
        Control::Right => "Direita",
        Control::Side => "Trocar lado",
        Control::Pause => "Pausar leitura",
        Control::Parry => "Drive Parry (MP+MK)",
        Control::Impact => "Drive Impact (HP+HK)",
        Control::Mode => "Treino / Luta",
        Control::Hide => "Esconder janela compacta",
        Control::Next => "Próximo combo",
        Control::Reset => "Zerar",
        Control::Confirm => "Pegou no jogo",
        Control::Rhythm => "Ouvir o ritmo",
        other => other.id(),
    }
}

fn status_text(s: StepStatus) -> &'static str {
    match s {
        StepStatus::Pending => "",
        StepStatus::Ok => "Certo",
        StepStatus::Fail => "Errado",
        StepStatus::Skip => "Não verificado",
    }
}

fn shortcut(b: &Bindings, c: Control) -> Option<String> {
    b.get(c).iter().find(|x| matches!(x, Binding::Key { .. })).map(binding_label)
}

/// O nome do botão com a tecla dele, quando há uma: "Zerar (F9)".
fn with_key(label: &str, key: Option<String>) -> String {
    key.map_or_else(|| label.to_owned(), |k| format!("{label} ({k})"))
}

fn save(b: &Bindings) {
    storage::set(BINDINGS_KEY, &save_bindings(b));
}

#[component]
pub fn Training(initial_combo: Option<String>) -> impl IntoView {
    let s = use_app();
    let (first_char, first_combo) = find_combo(initial_combo.as_deref());
    let character_id = RwSignal::new(first_char);
    let combo_id = RwSignal::new(first_combo);
    // só os combos de uma situação; sem ela, a escada inteira
    let situation = RwSignal::new(None::<Situation>);
    let bindings = RwSignal::new(load_bindings(storage::get(BINDINGS_KEY).as_deref()));
    let facing_right = RwSignal::new(true);
    let paused = RwSignal::new(false);
    let calibrating = RwSignal::new(None::<Control>);
    let entries = RwSignal::new(Vec::<Entry>::new());
    let clock = RwSignal::new(now());
    let streak = RwSignal::new(0u32);
    // cada modo tem o próprio som: quem treina com clique não quer ouvi-lo na luta
    let sounds = RwSignal::new((false, false));
    let both_sides = RwSignal::new(false);
    let kind = RwSignal::new(Kind::Combos);
    let drill_mode = Memo::new(move |_| kind.get() == Kind::Drills);
    let drill_idx = RwSignal::new(0usize);
    let socd = RwSignal::new(SocdMode::load(storage::get(SOCD_KEY).as_deref()));
    let recorder = StoredValue::new(Recorder::new(true));
    recorder.update_value(|r| r.set_socd(socd.get_untracked()));
    // o que está apertado agora, para o painel ao vivo (vale também na pausa)
    let held = RwSignal::new(BTreeSet::<Control>::new());
    // tempos do último acerto, para comparar o ritmo da tentativa seguinte
    let reference = RwSignal::new(Vec::<Option<f64>>::new());
    let last_hit = StoredValue::new(None::<Vec<Option<f64>>>);
    // o ritmo que diz se um golpe saiu cedo ou tarde; fica parado enquanto uma tentativa está na tela
    let tempo = RwSignal::new(None::<Tempo>);
    // "Pegou no jogo" acabou de valer: a janela compacta diz, porque nela não há avisos
    let saved = RwSignal::new(false);
    let saved_for = StoredValue::new(None::<f64>);
    let counted = StoredValue::new(None::<f64>);
    // passos certos que já soaram nesta tentativa
    let sounded = StoredValue::new((None::<f64>, 0usize));
    let idle = Idle::watch();
    let mode = Memo::new(move |_| s.hud.with(|h| h.mode));
    let fighting = Memo::new(move |_| mode.get() == Mode::Fight);
    let compact = Compact::new(mode.into());
    let sound_on = Memo::new(move |_| sounds.with(|&(train, fight)| if fighting.get() { fight } else { train }));

    let current = move || combo_of(character(&character_id.get()), &combo_id.get());
    let current_id = Memo::new(move |_| current().id.clone());
    // no treino de confirmação só entram os combos que têm um cancelamento para decidir
    let rungs_of = move |fighter: &'static Character, situation: Option<Situation>| {
        let mut list = ladder(&fighter.combos, situation);
        if kind.get() == Kind::Confirm {
            list.retain(|c| decision(&parse_combo_for(fighter, &c.input)).is_some());
        }
        list
    };
    let rungs = move || rungs_of(character(&character_id.get()), situation.get());
    let full_steps = Memo::new(move |_| {
        if drill_mode.get() {
            parse_combo(DRILLS[drill_idx.get()].2)
        } else {
            let mut steps = parse_combo_for(character(&character_id.get()), &current().input);
            s.history.with(|h| {
                if let Some(p) = h.practice(&current_id.get()) {
                    p.prove(&mut steps);
                }
            });
            steps
        }
    });
    let confirming = Memo::new(move |_| kind.get() == Kind::Confirm && !fighting.get());
    let mixing = RwSignal::new(false);
    // o trecho guarda de que combo é: trocar de combo nunca corta os passos do outro
    let chosen_piece = RwSignal::new(None::<(String, Piece)>);
    let piece = Memo::new(move |_| {
        let (id, piece) = chosen_piece.get()?;
        (kind.get() == Kind::Combos && !mixing.get() && id == current_id.get()).then_some(piece)
    });
    // a parte do combo que o Treino pede; a luta lê sempre o combo inteiro
    let part = Memo::new(move |_| match kind.get() {
        Kind::Confirm => full_steps.with(|st| decision(st)).map(|at| (0, at)),
        _ => piece.get(),
    });
    let train_steps = Memo::new(move |_| full_steps.with(|st| part.get().map_or_else(|| st.clone(), |p| cut(st, p))));
    let steps = Memo::new(move |_| if fighting.get() { full_steps.get() } else { train_steps.get() });
    let offset = Memo::new(move |_| if fighting.get() { 0 } else { part.get().map_or(0, |p| p.0) });
    // na luta os passos ficam neutros: quem fala é o `fight`
    let verdict = Memo::new(move |_| {
        steps.with(|st| {
            if fighting.get() { judge(st, &[], None) } else { entries.with(|en| judge(st, en, Some(clock.get()))) }
        })
    });
    let fight = Memo::new(move |_| {
        fighting.get().then(|| steps.with(|st| entries.with(|en| judge_fight(st, en, Some(clock.get())))))
    });
    let flash = RwSignal::new(None::<Flash>);
    let flash_seq = StoredValue::new(0u32);
    // o que já aconteceu com este combo, por lado da tela e por passo; zera junto com a série
    let session = RwSignal::new(Session::new(&train_steps.get_untracked()));
    // a luta tem a própria conta
    let fight_session = RwSignal::new(Session::new(&full_steps.get_untracked()));
    let shown = Memo::new(move |_| if fighting.get() { fight_session.get() } else { session.get() });
    let fight_total = Memo::new(move |_| fight_session.with(Session::total));
    let total = Memo::new(move |_| session.with(Session::total));
    let hits_of = move |side: Side| Memo::new(move |_| session.with(|x| x.side(side).tally.hits));
    let (p1_hits, p2_hits) = (hits_of(Side::P1), hits_of(Side::P2));

    let practice = Memo::new(move |_| {
        s.history.with(|h| h.practice(&current_id.get()).cloned()).filter(|_| !drill_mode.get()).unwrap_or_default()
    });
    let refresh_tempo = move || {
        let next = untrack(|| {
            let mut tempo = practice.with(|p| p.tempo(full_steps.with(Vec::len)))?;
            if let Some((start, end)) = part.get().filter(|_| !fighting.get()) {
                tempo.gaps = tempo.gaps[start..=end].to_vec();
                // o golpe que abre o trecho não vem depois de nenhum
                tempo.gaps[0] = None;
            }
            Some(tempo)
        });
        if tempo.with_untracked(|t| *t != next) {
            tempo.set(next);
        }
    };
    let has_timed = Memo::new(move |_| {
        kind.get() == Kind::Combos && piece.get().is_none() && steps.with(|st| (0..st.len()).any(|i| timed(st, i)))
    });
    // a última tentativa caiu só pelo tempo: (passo do combo inteiro, ms desde o golpe anterior)
    let mistimed = Memo::new(move |_| {
        let last = verdict.with(|v| v.finished.last().copied()).filter(|_| kind.get() == Kind::Combos)?;
        Some((last.failed_step? + offset.get(), last.off?))
    });
    let can_confirm = Memo::new(move |_| !fighting.get() && (has_timed.get() || mistimed.with(Option::is_some)));
    // quem saiu cedo ou tarde nesta tentativa, por passo
    let paces = Memo::new(move |_| {
        let one = |st: &[_], t: &Tempo, i: usize, gap: Option<f64>| {
            // com os tempos do jogo, o costume não tem o que acrescentar
            let useful = timed(st, i) && (t.confirmed || !simulated(st, i));
            pace(gap?, t.gaps.get(i).copied().flatten()?).filter(|_| useful)
        };
        tempo.with(|t| {
            let Some(t) = t else { return Vec::new() };
            steps.with(|st| verdict.with(|v| v.steps.iter().enumerate().map(|(i, x)| one(st, t, i, x.gap)).collect()))
        })
    });
    let confirmed = move || tempo.with(|t| t.as_ref().is_some_and(|t| t.confirmed));
    // o primeiro golpe fora do ritmo: é dele que os seguintes costumam vir atrás
    let off_beat = Memo::new(move |_| {
        let first = paces.with(|p: &Vec<Option<Pace>>| p.iter().enumerate().find_map(|(i, p)| Some((i, (*p)?))));
        first.map(|(i, p)| p.text_at(i + offset.get(), confirmed()))
    });
    // o golpe seguinte não veio: um golpe cedo ou tarde antes dele explica melhor que "demorou demais"
    let never_came = move || verdict.with(|v| v.finished.last().and_then(|a| a.broke) == Some(Break::Missing));

    // com o combo certo: o golpe fora do ritmo ou o que talvez o jogo não aceite
    let remark = Memo::new(move |_| {
        off_beat.get().or_else(|| {
            let (i, hint) = verdict.with(|v| v.steps.iter().enumerate().find_map(|(i, s)| Some((i, s.hint?))))?;
            Some(format!(
                "Passo {}: {}",
                i + 1 + offset.get(),
                hint.replacen("Baixo", "baixo", 1).replacen(':', ",", 1)
            ))
        })
    });

    // ritmo: os tempos do combo inteiro, dos quais o trecho mostra a parte dele
    let beats = Memo::new(move |_| {
        if kind.get() != Kind::Combos || fighting.get() {
            return Vec::new();
        }
        let all = full_steps.with(|st| rhythm(&character_id.get(), st, practice.with(|p| p.tempo(st.len())).as_ref()));
        let (start, end) = piece.get().unwrap_or((0, usize::MAX));
        let mut own: Vec<_> = all.unwrap_or_default().into_iter().filter(|b| (start..=end).contains(&b.step)).collect();
        own.iter_mut().for_each(|b| b.step -= start);
        if let Some(first) = own.first_mut() {
            first.frames = 0;
        }
        own
    });
    let slow = RwSignal::new(false);
    let lit = RwSignal::new(None::<usize>);
    let rhythm_seq = StoredValue::new(0u32);
    let stop_rhythm = move || {
        rhythm_seq.update_value(|n| *n += 1);
        lit.set(None);
        arcade_audio::hush();
    };
    let play_rhythm = move || {
        let beats = beats.get_untracked();
        if beats.is_empty() {
            return s.toasts.failed("Este treino não tem um ritmo para ouvir.");
        }
        stop_rhythm();
        let id = rhythm_seq.get_value();
        let speed = if slow.get_untracked() { 2.0 } else { 1.0 };
        let mut at = LEAD_MS;
        let mut clicks = Vec::new();
        for beat in beats {
            at += f64::from(beat.frames) * FRAME_MS * speed;
            clicks.push(at / 1000.0);
            let light = move |on: Option<usize>, from: Option<usize>, after: f64| {
                set_timeout(
                    move || {
                        let playing = rhythm_seq.try_get_value() == Some(id);
                        if playing && from.is_none_or(|step| lit.get_untracked() == Some(step)) {
                            lit.set(on);
                        }
                    },
                    Duration::from_millis(after as u64),
                );
            };
            light(Some(beat.step), None, at);
            light(None, Some(beat.step), at + LIT_MS);
        }
        arcade_audio::play_rhythm(&clicks);
    };
    on_cleanup(arcade_audio::hush);
    // os golpes certos da tentativa, para comparar com o ritmo
    let played = Memo::new(move |_| {
        verdict.with(|v| {
            let right = v.steps.iter().enumerate().filter(|(_, x)| x.status == StepStatus::Ok);
            right.map(|(i, x)| (i, x.gap.map_or(0, |ms| u32::try_from(frames(ms)).unwrap_or(0)))).collect::<Vec<_>>()
        })
    });

    // confirmação: a rodada em andamento, como ela acabou e a conta
    let round = RwSignal::new(None::<Round>);
    let score = RwSignal::new(Score::default());
    // a rodada que está na tela: a anterior some assim que outra tentativa começa
    let shown_round = Memo::new(move |_| {
        let started_at = verdict.with(|v| v.started_at);
        round.get().filter(|r| confirming.get() && started_at == Some(r.started_at))
    });
    // o resultado de uma rodada não muda mais: um aperto atrasado, ou o que abre a seguinte, é outra história
    let settled = RwSignal::new(None::<(f64, Outcome)>);
    let outcome = Memo::new(move |_| {
        let round = shown_round.get()?;
        if let Some((_, end)) = settled.get().filter(|(at, _)| *at == round.started_at) {
            return Some(end);
        }
        verdict.with(|v| review(&round, v))
    });
    Effect::new(move |_| {
        let live = verdict.with(|v| v.started_at.filter(|_| !v.done)).filter(|_| confirming.get());
        let Some(started_at) = live else { return };
        if round.with_untracked(|r| r.is_some_and(|r| r.started_at == started_at)) {
            return;
        }
        round.set(Some(Round { started_at, hit: js_sys::Math::random() < 0.5, signal_at: None }));
        let contact =
            f64::from(full_steps.with_untracked(|st| signal_after(&character_id.get_untracked(), st))) * FRAME_MS;
        set_timeout(
            move || {
                let live = verdict.try_with_untracked(|v| v.started_at == Some(started_at) && !v.done);
                if live == Some(true) {
                    round.update(|r| {
                        if let Some(r) = r.as_mut().filter(|r| r.started_at == started_at) {
                            r.signal_at = Some(now());
                        }
                    });
                }
            },
            Duration::from_millis((contact - (now() - started_at)).max(0.0) as u64),
        );
    });

    // mistura: a conta que atravessa os combos e o aviso do que acabou de entrar
    let mix = RwSignal::new(Mix::default());
    let swapped = RwSignal::new(None::<String>);
    let pool = move || untrack(|| s.history.with(|h| known(&rungs(), |id| s.is_learned(id), h)));

    // quem sai do combo e volta encontra ele inteiro
    Effect::new(move |before: Option<String>| {
        let id = current_id.get();
        if before.is_some_and(|b| b != id) {
            chosen_piece.set(None);
        }
        id
    });
    // da próxima vez, o Treino abre neste combo (só no modo de combos)
    Effect::new(move |_| {
        if !drill_mode.get() {
            s.set_last_combo(&current_id.get());
        }
    });
    // de quem é a nota e que siglas a gaveta explica primeiro
    Effect::new(move |_| {
        let view = InView { fighter: character(&character_id.get()), input: Some(current().input.as_str()) };
        s.in_view.set((!drill_mode.get()).then_some(view));
    });
    on_cleanup(move || s.in_view.set(None));

    // recomeça a leitura, sem mexer nas contas
    let clear_reading = move || {
        // quem zera segurando uma direção continua com ela (e com a carga)
        recorder.update_value(|r| {
            r.reset();
            r.sync();
        });
        counted.set_value(None);
        entries.set(recorder.with_value(|r| r.entries().to_vec()));
        reference.set(Vec::new());
        last_hit.set_value(None);
        flash.set(None);
        round.set(None);
        swapped.set(None);
        refresh_tempo();
    };
    // zera a conta do modo que está à vista
    let reset = move || {
        idle.wake();
        clear_reading();
        if fighting.get_untracked() {
            fight_session.set(Session::new(&full_steps.get_untracked()));
        } else {
            streak.set(0);
            session.set(Session::new(&train_steps.get_untracked()));
            score.set(Score::default());
            mix.set(Mix::default());
        }
    };
    // outro combo: as duas contas eram do anterior
    let restart = move || {
        idle.wake();
        clear_reading();
        stop_rhythm();
        streak.set(0);
        score.set(Score::default());
        session.set(Session::new(&train_steps.get_untracked()));
        fight_session.set(Session::new(&full_steps.get_untracked()));
    };
    let go_to = move |id: String| {
        combo_id.set(id);
        restart();
    };
    // outro dos combos que a pessoa já sabe; a sequência continua
    let swap = move |note: &str| {
        let next = draw(&pool(), &current_id.get_untracked(), js_sys::Math::random());
        if let Some(next) = next {
            let kept = streak.get_untracked();
            go_to(next.id.clone());
            streak.set(kept);
            swapped.set(Some(format!("{note}Agora: {}", next.name)));
        }
    };
    let toggle_mix = move || {
        if mixing.get_untracked() {
            mixing.set(false);
            return restart();
        }
        let pool = pool();
        if pool.len() < MIN_COMBOS {
            let why = format!(
                "Marque pelo menos {MIN_COMBOS} combos deste lutador como aprendidos, ou acerte {GOAL} seguidos neles."
            );
            return s.toasts.failed(why);
        }
        mixing.set(true);
        mix.set(Mix::default());
        restart();
        if !pool.iter().any(|c| c.id == current_id.get_untracked()) {
            swap("");
        }
    };
    // outro lutador ou outra situação: pode não haver mais o que misturar
    Effect::new(move |_| {
        character_id.track();
        situation.track();
        if mixing.get_untracked() && pool().len() < MIN_COMBOS {
            mixing.set(false);
            s.toasts.done("Mistura desligada", Some("Aqui há menos de dois combos que você já sabe.".to_owned()));
        }
    });
    // o degrau seguinte da escada do lutador; no fim dela, volta ao começo
    let next_combo = move || {
        if drill_mode.get_untracked() {
            drill_idx.update(|i| *i = (*i + 1) % DRILLS.len());
            return restart();
        }
        if mixing.get_untracked() {
            return swap("");
        }
        let rungs = untrack(rungs);
        let next = ladder_neighbors(&rungs, &current_id.get_untracked()).1.or(rungs.first().copied());
        if let Some(next) = next {
            go_to(next.id.clone());
        }
    };
    // escolhe a situação; se o combo aberto não é dela, abre o primeiro que é
    let pick_situation = move |to: Option<Situation>| {
        situation.set(to);
        let rungs = untrack(rungs);
        if let Some(first) = rungs.first().filter(|_| !rungs.iter().any(|c| c.id == current_id.get_untracked())) {
            go_to(first.id.clone());
        }
    };
    let pick_kind = move |to: Kind| {
        mixing.set(false);
        kind.set(to);
        if to == Kind::Confirm {
            // a luta é o jogo de verdade; aqui quem sorteia é o app
            s.hud.update(|h| h.mode = Mode::Train);
            let none = untrack(rungs).is_empty();
            pick_situation(situation.get_untracked().filter(|_| !none));
        }
        restart();
    };
    let board = NodeRef::<html::Section>::new();
    let pick_piece = move |to: Option<Piece>| {
        chosen_piece.set(to.map(|p| (current_id.get_untracked(), p)));
        restart();
    };
    // só do combo inteiro se tira um trecho
    let drill = Signal::derive(move || {
        let whole = kind.get() == Kind::Combos && !mixing.get() && (fighting.get() || piece.get().is_none());
        whole.then(|| Drill {
            allowed: Callback::new(move |i| full_steps.with(|st| around(st, i)).is_some()),
            start: Callback::new(move |i| {
                s.hud.update(|h| h.mode = Mode::Train);
                pick_piece(full_steps.with_untracked(|st| around(st, i)));
                if let Some(board) = board.get_untracked() {
                    board.scroll_into_view();
                }
            }),
        })
    });
    // a pessoa viu o combo pegar: o tempo do último acerto vira a referência
    let confirm_hit = move || {
        if fighting.get_untracked() || kind.get_untracked() != Kind::Combos {
            return;
        }
        // reprovado pela simulação, mas a pessoa viu pegar: quem manda é o jogo
        if let Some((step, gap)) = mistimed.get_untracked() {
            let count = full_steps.with_untracked(Vec::len);
            s.history.update(|h| h.teach(&current_id.get_untracked(), count, step, gap));
            saved_for.set_value(verdict.with_untracked(|v| v.started_at));
            saved.set(true);
            let text = format!("O passo {} agora vale nesse tempo.", step + 1);
            return s.toasts.done("Tempo guardado", Some(text));
        }
        if piece.get_untracked().is_some() {
            return s.toasts.failed("Volte ao combo inteiro para guardar o tempo.");
        }
        if !has_timed.get_untracked() {
            return s.toasts.failed("Neste combo, apertar cedo não derruba: não há tempo para guardar.");
        }
        if total.get_untracked().hits == 0 {
            return s.toasts.failed("Acerte o combo primeiro e depois confirme.");
        }
        s.history.update(|h| {
            h.confirm(&current_id.get_untracked());
        });
        refresh_tempo();
        saved_for.set_value(verdict.with_untracked(|v| v.started_at));
        saved.set(true);
        s.toasts.done("Tempo guardado", Some("Cedo e tarde agora são medidos por esse acerto.".to_owned()));
    };
    let forget_confirmed = move |()| {
        s.history.update(|h| h.forget_confirmed(&current_id.get_untracked()));
        refresh_tempo();
    };
    let switch_mode = move |to: Mode| s.hud.update(|h| h.mode = to);
    // na luta a leitura é gravada como quem olha para a direita: o juiz descobre o lado sozinho
    Effect::new(move |_| {
        let right = fighting.get() || facing_right.get_untracked();
        recorder.update_value(|r| r.set_facing(right, now()));
        clear_reading();
    });
    let toggle_sound = move || {
        let in_fight = fighting.get_untracked();
        sounds.update(|(train, fight)| {
            let on = if in_fight { fight } else { train };
            *on = !*on;
        });
        // ligar já toca o clique: a pessoa ouve o que escolheu e o navegador libera o som
        if sound_on.get_untracked() {
            arcade_audio::play(Tone::Step);
        }
    };
    let flip_side = move || {
        if fighting.get_untracked() {
            return;
        }
        let f = !facing_right.get_untracked();
        facing_right.set(f);
        recorder.update_value(|r| r.set_facing(f, now()));
        if !paused.get_untracked() {
            recorder.update_value(Recorder::sync);
            entries.set(recorder.with_value(|r| r.entries().to_vec()));
        }
    };
    let toggle_pause = move || {
        paused.update(|p| *p = !*p);
        if !paused.get_untracked() {
            recorder.update_value(Recorder::sync);
            entries.set(recorder.with_value(|r| r.entries().to_vec()));
        }
    };
    let pick_socd = move |mode: SocdMode| {
        socd.set(mode);
        storage::set(SOCD_KEY, mode.id());
        recorder.update_value(|r| r.set_socd(mode));
    };

    let on_event = Rc::new(move |e: InputEvent| {
        idle.wake();
        held.update(|h| {
            if e.down {
                h.insert(e.control);
            } else {
                h.remove(&e.control);
            }
        });
        let action: Option<&dyn Fn()> = match e.control {
            Control::Pause => Some(&toggle_pause),
            Control::Side => Some(&flip_side),
            Control::Mode => Some(&move || switch_mode(mode.get_untracked().other())),
            Control::Hide => Some(&move || compact.toggle_hidden()),
            Control::Next => Some(&next_combo),
            Control::Reset => Some(&reset),
            Control::Confirm => Some(&confirm_hit),
            Control::Rhythm => Some(&play_rhythm),
            _ => None,
        };
        if let Some(action) = action {
            if e.down {
                action();
            }
            return;
        }
        // pausado: direções só são acompanhadas (soltar ↓ na pausa não pode deixá-la presa),
        // sem entrar no histórico que o juiz lê
        if paused.get_untracked() {
            recorder.update_value(|r| {
                r.track(&e);
            });
            return;
        }
        recorder.update_value(|r| r.feed(&e));
        clock.set(now());
        entries.set(recorder.with_value(|r| r.entries().to_vec()));
        if e.down && !e.control.buttons().is_empty() {
            set_timeout(
                move || {
                    // a pessoa pode ter saído do Treino nesse meio-tempo
                    let _ = clock.try_set(now());
                },
                Duration::from_millis(SETTLE_MS),
            );
        }
    });
    let notice = RwSignal::new(None::<Notice>);
    let notice_seq = StoredValue::new(0u32);
    let notify = move |text: String, undo: Bindings| {
        let id = notice_seq.get_value() + 1;
        notice_seq.set_value(id);
        notice.set(Some(Notice { id, text, undo }));
        set_timeout(
            move || {
                // a pessoa pode ter saído do Treino antes de o aviso vencer
                if notice.try_with_untracked(|n| n.as_ref().map(|n| n.id)).flatten() == Some(id) {
                    let _ = notice.try_set(None);
                }
            },
            Duration::from_millis(NOTICE_MS),
        );
    };
    let undo = move |_| {
        if let Some(n) = notice.get_untracked() {
            save(&n.undo);
            bindings.set(n.undo);
            notice.set(None);
        }
    };

    let on_capture = Rc::new(move |b: Option<Binding>| {
        if let (Some(b), Some(c)) = (b, calibrating.get_untracked()) {
            let prev = bindings.get_untracked();
            // a tecla (ou o botão) sai de quem a usava: avisa em vez de trocar calado
            let owners = binding_owners(&prev, &b, c);
            bindings.update(|p| *p = set_binding(p, c, b.clone()));
            bindings.with_untracked(save);
            if !owners.is_empty() {
                let key = matches!(b, Binding::Key { .. });
                let empty: Vec<Control> = bindings.with_untracked(|now| {
                    owners
                        .iter()
                        .copied()
                        .filter(|&o| !now.get(o).iter().any(|x| matches!(x, Binding::Key { .. }) == key))
                        .collect()
                });
                let mut text =
                    format!("{} era de {}; agora é de {}.", binding_label(&b), names(&owners), control_label(c));
                if !empty.is_empty() {
                    let what = if key { "tecla" } else { "botão de controle" };
                    text.push_str(&format!(" {} ficou sem {what}.", names(&empty)));
                }
                notify(text, prev);
            }
        }
        calibrating.set(None);
    });
    let inputs = use_inputs(bindings, calibrating, on_event, on_capture);

    // relógio para perceber quando o próximo golpe não veio a tempo — só durante uma tentativa em andamento
    let running = Memo::new(move |_| {
        verdict.with(|v| v.started_at.is_some() && !v.done) || fight.with(|f| f.as_ref().is_some_and(|f| f.live))
    });
    Effect::new(move |_| {
        if !running.get() {
            return;
        }
        let h = set_interval_with_handle(move || clock.set(now()), Duration::from_millis(TICK_MS)).ok();
        on_cleanup(move || {
            if let Some(h) = h {
                h.clear();
            }
        });
    });

    // na luta: conta a tentativa e acende o resultado por um instante
    Effect::new(move |_| {
        fight.with(|f| {
            let Some(f) = f else { return };
            let last_counted = counted.get_value();
            let fresh = f.attempts.iter().filter(|a| last_counted.is_none_or(|t| a.attempt.started_at > t));
            fight_session.update(|x| fresh.clone().for_each(|a| x.record(a.side, &a.attempt)));
            if !drill_mode.get_untracked() && fresh.clone().next().is_some() {
                let id = current_id.get_untracked();
                s.history.update(|h| {
                    fresh.clone().for_each(|a| h.record(&id, today(), Mode::Fight, a.attempt.success, 0));
                });
            }
            let Some(last) = fresh.max_by(|a, b| a.attempt.started_at.total_cmp(&b.attempt.started_at)) else {
                return;
            };
            counted.set_value(Some(last.attempt.started_at));
            let success = last.attempt.success;
            let why = f.reason.as_deref().map_or("Quebrou", short_reason);
            let id = flash_seq.get_value() + 1;
            flash_seq.set_value(id);
            flash.set(Some(Flash { id, success, text: if success { "Saiu" } else { why }.to_owned() }));
            if sound_on.get_untracked() {
                arcade_audio::play(if success { Tone::Combo } else { Tone::Miss });
            }
            set_timeout(
                move || {
                    if flash.try_with_untracked(|f| f.as_ref().map(|f| f.id)).flatten() == Some(id) {
                        flash.set(None);
                    }
                },
                Duration::from_millis(FLASH_MS),
            );
        });
    });

    // cada tentativa terminada conta uma vez
    Effect::new(move |_| {
        verdict.with(|v| {
            let mut cue = None;
            let mut turn = None;
            // inclui a tentativa que quebrou num aperto que já abriu a seguinte
            let fresh = v.finished.iter().filter(|a| counted.get_value().is_none_or(|last| a.started_at > last));
            for a in fresh.copied().collect::<Vec<_>>() {
                counted.set_value(Some(a.started_at));
                if confirming.get_untracked() {
                    // quem conta é o resultado da rodada: segurar na defesa também é acertar
                    continue;
                }
                let ok = a.success;
                session.update(|x| x.record(Side::facing(facing_right.get_untracked()), &a));
                streak.update(|s| *s = if ok { *s + 1 } else { 0 });
                let mixed = mixing.get_untracked();
                if mixed && mix.try_update(|m| m.count(ok)) == Some(true) {
                    turn = Some((a.started_at, ok));
                }
                // um trecho não é o combo: não entra no histórico dele
                if kind.get_untracked() == Kind::Combos && piece.get_untracked().is_none() {
                    let id = current_id.get_untracked();
                    // misturando, a sequência é de vários combos
                    let run = if mixed { u32::from(ok) } else { streak.get_untracked() };
                    s.history.update(|h| {
                        h.record(&id, today(), Mode::Train, ok, run);
                        // os tempos na tela são os da tentativa mais nova
                        if ok && v.started_at == Some(a.started_at) {
                            h.hit(&id, &v.steps.iter().map(|s| s.gap).collect::<Vec<_>>());
                        }
                    });
                }
                cue = Some(if ok { Tone::Combo } else { Tone::Miss });
            }
            let right = v.steps.iter().filter(|x| x.status == StepStatus::Ok).count();
            let (attempt, before) = sounded.get_value();
            let deciding = confirming.get_untracked();
            if cue.is_none() && !(deciding && v.done) && right > if attempt == v.started_at { before } else { 0 } {
                cue = Some(Tone::Step);
            }
            sounded.set_value((v.started_at, right));
            if let Some(tone) = cue
                && sound_on.get_untracked()
            {
                arcade_audio::play(tone);
            }
            // guardar um tempo muda o veredito da mesma tentativa: o aviso só sai na próxima
            if saved_for.get_value() != v.started_at {
                saved.set(false);
            }
            // só ao começar outra tentativa o acerto anterior vira a referência
            if !v.success {
                refresh_tempo();
                if let Some(gaps) = last_hit.get_value() {
                    reference.set(gaps);
                    last_hit.set_value(None);
                }
            } else {
                last_hit.set_value(Some(v.steps.iter().map(|s| s.gap).collect()));
            }
            if let Some((started_at, ok)) = turn {
                let id = current_id.get_untracked();
                set_timeout(
                    move || {
                        // quem já começou outra tentativa termina ela neste combo
                        let idle = verdict.try_with_untracked(|v| v.started_at.is_none_or(|t| t == started_at));
                        if idle == Some(true) && mixing.get_untracked() && current_id.get_untracked() == id {
                            swap(if ok { "Acertou! " } else { "" });
                        }
                    },
                    Duration::from_millis(SWAP_MS),
                );
            }
        });
    });

    // cada rodada de confirmação conta uma vez
    Effect::new(move |_| {
        let (Some(end), Some(r)) = (outcome.get(), round.get_untracked()) else { return };
        if settled.with_untracked(|s| s.as_ref().is_some_and(|(at, _)| *at == r.started_at)) {
            return;
        }
        score.update(|x| x.count(&r, &end));
        if !matches!(end, Outcome::Broken(_)) {
            streak.update(|n| *n = if end.right() { *n + 1 } else { 0 });
        }
        if sound_on.get_untracked() {
            arcade_audio::play(if end.right() { Tone::Combo } else { Tone::Miss });
        }
        settled.set(Some((r.started_at, end)));
    });

    let restore_defaults = move |_| {
        let d = default_bindings();
        let prev = bindings.get_untracked();
        save(&d);
        bindings.set(d.clone());
        if prev != d {
            notify("Teclas e botões voltaram ao padrão.".to_owned(), prev);
        }
    };

    // o que os passos mostram: na confirmação, segurar na defesa é o certo e terminar nela é o erro
    let shown_verdict = Memo::new(move |_| {
        let mut v = verdict.get();
        if let Some(last) = v.steps.last_mut() {
            match outcome.get() {
                Some(Outcome::Held) => {
                    last.status = StepStatus::Ok;
                    last.reason = None;
                }
                Some(Outcome::Unsafe) => {
                    last.status = StepStatus::Fail;
                    last.reason = Some("Estava defendido: era para segurar".to_owned());
                }
                _ => {}
            }
        }
        v
    });

    // o golpe que o jogador deve fazer agora: o primeiro passo ainda em aberto de uma tentativa viva
    let current_step = Memo::new(move |_| {
        verdict.with(|v| {
            if paused.get() || v.done {
                return None;
            }
            Some(v.steps.iter().position(|x| x.status == StepStatus::Pending).unwrap_or(0))
        })
    });
    // onde o feixe corre: no passo da vez ou, com a tentativa encerrada, no passo que abre a próxima
    let beam = Memo::new(move |_| {
        let opening = verdict.with(|v| v.steps.iter().position(|x| x.status != StepStatus::Skip).unwrap_or(0));
        current_step.get().or((!paused.get()).then_some(opening))
    });
    // o passo que a janela compacta amplia; depois de um erro, é o que quebrou, para dar tempo de ler o motivo
    let focus = Memo::new(move |_| {
        shown_verdict.with(|v| {
            let at = |status| v.steps.iter().position(|x| x.status == status);
            if v.done { at(StepStatus::Fail) } else { at(StepStatus::Pending) }.unwrap_or(0)
        })
    });
    // do primeiro ao último golpe lido da tentativa
    let attempt_ms =
        Memo::new(move |_| verdict.with(|v| v.steps.iter().filter_map(|x| x.gap).sum::<f64>().round() as u32));
    let by_side = Memo::new(move |_| both_sides.get() && !mixing.get() && !confirming.get());
    let won = Memo::new(move |_| {
        if mixing.get() || confirming.get() {
            return false;
        }
        if both_sides.get() { p1_hits.get() >= SIDE_GOAL && p2_hits.get() >= SIDE_GOAL } else { streak.get() >= GOAL }
    });

    let figures = Memo::new(move |_| {
        if confirming.get() {
            let Score { hit, blocked, .. } = score.get();
            return Tally { attempts: hit.attempts + blocked.attempts, hits: hit.hits + blocked.hits };
        }
        if mixing.get() { mix.get().tally } else { total.get() }
    });
    // na confirmação, o texto do quadro é o sinal: quem não vê a tela também precisa ouvi-lo
    let confirm_text = Memo::new(move |_| {
        if let Some(end) = outcome.get() {
            return end.text();
        }
        match shown_round.get().and_then(|r| r.signal_at.map(|_| r.hit)) {
            Some(true) => "Acertou: termine!".to_owned(),
            Some(false) => "Defendeu: segure!".to_owned(),
            None if shown_round.get().is_some() => "Espere o sinal…".to_owned(),
            None => "Comece o combo e espere o sinal.".to_owned(),
        }
    });

    let status_key = Memo::new(move |_| {
        let flashed = flash.with(|f| f.as_ref().map(|f| f.id));
        let called = shown_round.with(|r| r.and_then(|r| r.signal_at).is_some());
        verdict.with(|v| (v.started_at.map(f64::to_bits), v.done, paused.get(), flashed, called))
    });
    let status = Memo::new(move |_| {
        if fighting.get() && !paused.get() {
            return flash.with(|f| f.as_ref().map_or_else(|| "Lendo a luta.".to_owned(), |f| f.text.clone()));
        }
        verdict.with(|v| {
            if paused.get() {
                "Leitura pausada.".to_owned()
            } else if confirming.get() {
                confirm_text.get()
            } else if v.started_at.is_none() {
                match piece.get() {
                    Some(p) => format!("Faça só os {}.", piece::label(p).to_lowercase()),
                    None => swapped.get().unwrap_or_else(|| "Faça o combo.".to_owned()),
                }
            } else if v.done && v.success {
                remark.get().map_or_else(|| "Acertou!".to_owned(), |text| format!("Acertou! {text}."))
            } else if v.done {
                let reason = v.steps.iter().find(|s| s.status == StepStatus::Fail).and_then(|s| s.reason.clone());
                let reason = reason.unwrap_or_else(|| "tente de novo.".to_owned());
                match off_beat.get().filter(|_| never_came()) {
                    Some(text) => format!("Errou: {}. {text}.", reason.trim_end_matches('.')),
                    None => format!("Errou: {reason}"),
                }
            } else {
                match (off_beat.get(), &v.restarted_after) {
                    (Some(text), _) => text,
                    (None, Some(why)) => format!("Recomeçou. Antes: {why}"),
                    (None, None) => "Continue…".to_owned(),
                }
            }
        })
    });
    let tone = move || {
        if let Some(success) = flash.with(|f| f.as_ref().map(|f| f.success)) {
            return if success { "ok" } else { "fail" };
        }
        verdict.with(|v| {
            if paused.get() {
                "paused"
            } else if confirming.get() {
                outcome.with(|o| o.as_ref().map_or("idle", |o| if o.right() { "ok" } else { "fail" }))
            } else if !v.done {
                "idle"
            } else if v.success {
                "ok"
            } else {
                "fail"
            }
        })
    };
    let key_of = move |c: Control| bindings.with(|b| shortcut(b, c));
    let side_key = move || key_of(Control::Side);
    let pause_key = move || key_of(Control::Pause);
    let combo_name = Memo::new(move |_| {
        if drill_mode.get() {
            return DRILLS[drill_idx.get()].1.to_owned();
        }
        let name = current().name.clone();
        piece.get().map_or_else(|| name.clone(), |p| format!("{name}: {}", piece::label(p).to_lowercase()))
    });
    // a linha de baixo da janela compacta: sempre no mesmo lugar, com o nome do combo quando não há o que dizer
    let hud_line = Memo::new(move |_| {
        let fits = |why: &str| {
            let why = why.trim_end_matches('.');
            if why.chars().count() <= LINE_CHARS { why } else { short_reason(why) }.to_owned()
        };
        verdict.with(|v| {
            if paused.get() {
                ("paused", "Leitura pausada".to_owned())
            } else if saved.get() {
                ("ok", "Tempo guardado".to_owned())
            } else if confirming.get() {
                let tone = match (outcome.get(), shown_round.with(|r| r.and_then(|r| r.signal_at))) {
                    (Some(end), _) => {
                        if end.right() {
                            "ok"
                        } else {
                            "fail"
                        }
                    }
                    (None, Some(_)) => "warn",
                    (None, None) => return ("name", combo_name.get()),
                };
                (tone, confirm_text.get())
            } else if v.done && v.success {
                match remark.get().filter(|_| !won.get()) {
                    Some(text) => ("warn", format!("Acertou! {text}")),
                    None => ("ok", if won.get() { "Acertou! Combo dominado" } else { "Acertou!" }.to_owned()),
                }
            } else if v.done {
                let why = v.steps.iter().find_map(|s| s.reason.as_deref()).unwrap_or("Tente de novo");
                ("fail", off_beat.get().filter(|_| never_came()).unwrap_or_else(|| fits(why)))
            } else if let Some(text) = off_beat.get() {
                ("warn", text)
            } else if let Some(why) = &v.restarted_after {
                ("fail", fits(&format!("Antes: {why}")))
            } else {
                ("name", combo_name.get())
            }
        })
    });
    let hud_status = Memo::new(move |_| shown_verdict.with(|v| v.steps.iter().map(|x| x.status).collect::<Vec<_>>()));
    let hud_focus = Memo::new(move |_| (!fighting.get()).then(|| lit.get().unwrap_or_else(|| focus.get())));
    let tally = Memo::new(move |_| {
        let t = fight_total.get();
        if t.attempts == 0 { "0".to_owned() } else { format!("{} de {}", t.hits, t.attempts) }
    });
    let mode_buttons = move || {
        view! {
            <div class="segmented modes" role="group" aria-label="Modo da leitura">
                {[Mode::Train, Mode::Fight]
                    .map(|m| {
                        view! {
                            <button
                                type="button"
                                aria-pressed=move || (mode.get() == m).to_string()
                                title=move || with_key("Treino / Luta", key_of(Control::Mode))
                                on:click=move |_| switch_mode(m)
                            >
                                {m.label()}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        }
    };

    view! {
        <div class="page training">
            <header class="page__header training__header">
                <h1>"Treino"</h1>
                <p class="page__lede">
                    "Escolha um combo e faça no jogo. O app lê o seu teclado ou controle (não o jogo) e mostra onde o combo quebrou."
                </p>
            </header>

            <form class="filters training__pick" on:submit=|e| e.prevent_default()>
                <div class="segmented segmented--three" role="group" aria-label="Modo de treino">
                    <button
                        type="button"
                        aria-pressed=move || (kind.get() == Kind::Combos).to_string()
                        on:click=move |_| pick_kind(Kind::Combos)
                    >
                        "Combos"
                    </button>
                    <button
                        type="button"
                        aria-pressed=move || drill_mode.get().to_string()
                        on:click=move |_| pick_kind(Kind::Drills)
                    >
                        "Movimentos"
                    </button>
                    <button
                        type="button"
                        aria-pressed=move || (kind.get() == Kind::Confirm).to_string()
                        title="Terminar o combo no acerto e segurar na defesa"
                        on:click=move |_| pick_kind(Kind::Confirm)
                    >
                        "Confirmação"
                    </button>
                </div>
                {move || {
                    if drill_mode.get() {
                        view! {
                            <label>
                                <span>"Movimento"</span>
                                <select on:change=move |e| {
                                    if let Ok(i) = event_target_value(&e).parse::<usize>() {
                                        drill_idx.set(i.min(DRILLS.len() - 1));
                                        restart();
                                    }
                                }>
                                    {DRILLS
                                        .iter()
                                        .enumerate()
                                        .map(|(i, &(id, label, _))| {
                                            view! {
                                                <option value=i.to_string() prop:selected=move || drill_idx.get() == i data-id=id>
                                                    {label}
                                                </option>
                                            }
                                        })
                                        .collect_view()}
                                </select>
                            </label>
                        }
                            .into_any()
                    } else {
                        view! {
                            <label>
                                <span>"Personagem"</span>
                                <select on:change=move |e| {
                                    let next = character(&event_target_value(&e));
                                    character_id.set(next.id.clone());
                                    combo_id.set(by_difficulty(&next.combos)[0].id.clone());
                                    restart();
                                    // nem todo lutador tem combo de toda situação
                                    let none = untrack(rungs).is_empty();
                                    pick_situation(situation.get_untracked().filter(|_| !none));
                                }>
                                    <CharacterOptions
                                        characters=with_combos().collect()
                                        selected=Signal::derive(move || character(&character_id.get()).id.clone())
                                    />
                                </select>
                            </label>
                            <label>
                                <span>"Situação"</span>
                                <select on:change=move |e| pick_situation(Situation::from_id(&event_target_value(&e)))>
                                    <option value="" prop:selected=move || situation.get().is_none()>"Todas"</option>
                                    {move || {
                                        let fighter = character(&character_id.get());
                                        s.current_game()
                                            .situations
                                            .iter()
                                            .filter(|&&x| !rungs_of(fighter, Some(x)).is_empty())
                                            .map(|&x| view! {
                                                <option value=x.id() prop:selected=move || situation.get() == Some(x)>
                                                    {situation_label(x)}
                                                </option>
                                            })
                                            .collect_view()
                                    }}
                                </select>
                            </label>
                            <label>
                                <span>"Combo"</span>
                                <select on:change=move |e| {
                                    combo_id.set(event_target_value(&e));
                                    restart();
                                }>
                                    {move || {
                                        rungs()
                                            .into_iter()
                                            .map(|c| {
                                                let id = c.id.clone();
                                                view! {
                                                    <option value=c.id.clone() prop:selected=move || current_id.get() == id>
                                                        {c.name.clone()}
                                                    </option>
                                                }
                                            })
                                            .collect_view()
                                    }}
                                </select>
                            </label>
                            <LadderNav
                                ladder=Signal::derive(rungs)
                                combo_id=current_id
                                on_pick=move |id| go_to(id)
                            />
                            {move || {
                                let whole = kind.get() == Kind::Combos && !mixing.get();
                                let parts = full_steps.with(|st| pieces(st));
                                (whole && !parts.is_empty()).then(|| view! {
                                    <label>
                                        <span>"Trecho"</span>
                                        <select on:change=move |e| {
                                            let picked = event_target_value(&e).parse::<usize>().ok();
                                            let parts = full_steps.with_untracked(|st| pieces(st));
                                            pick_piece(picked.and_then(|i| parts.get(i).copied()));
                                        }>
                                            <option value="" prop:selected=move || piece.get().is_none()>"Combo inteiro"</option>
                                            {parts
                                                .into_iter()
                                                .enumerate()
                                                .map(|(i, p)| view! {
                                                    <option value=i.to_string() prop:selected=move || piece.get() == Some(p)>
                                                        {piece::label(p)}
                                                    </option>
                                                })
                                                .collect_view()}
                                        </select>
                                    </label>
                                })
                            }}
                            <Show when=move || kind.get() == Kind::Combos>
                                <button
                                    type="button"
                                    class="btn btn--secondary"
                                    aria-pressed=move || mixing.get().to_string()
                                    title="Sorteia entre os combos que você já sabe e troca a cada acerto ou a cada dois erros seguidos"
                                    on:click=move |_| toggle_mix()
                                >
                                    <Icon name=IconName::Swap />
                                    "Misturar os que já sei"
                                </button>
                            </Show>
                        }
                            .into_any()
                    }
                }}
            </form>

            <section class=move || format!("board board--{}", tone()) aria-label="Combo em treino" node_ref=board>
                <div class="board__top">
                    <div class="board__now">
                        <Show when=move || !fighting.get()>
                        <p
                            class="board__side"
                            class:board__side--p2=move || !facing_right.get()
                            title=move || if facing_right.get() { "Você está do lado esquerdo da tela" } else { "Você está do lado direito da tela" }
                        >
                            <span class="sr">"Lado "</span>
                            {move || if facing_right.get() { "P1" } else { "P2" }}
                        </p>
                        </Show>
                        // o texto troca dentro da mesma região viva; recriar o span reinicia só a animação de entrada
                        <p role="status" class="board__status">
                            {move || {
                                status_key.track();
                                view! { <span class="board__status-text">{move || status.get()}</span> }
                            }}
                        </p>
                    </div>
                    <Show
                        when=move || !fighting.get()
                        fallback=move || view! {
                            <p class="board__tally" title="Tentativas de combo que saíram nesta luta">
                                <span class="sr">"Combos que saíram: "</span>
                                <strong data-testid="tally">{tally}</strong>
                            </p>
                        }
                    >
                    <div class="board__streak">
                        <p class="board__streak-count">
                            <span class="board__streak-num" data-testid="streak"><RollingNumber value=streak /></span>
                            <span class="board__streak-label">"seguidos"</span>
                        </p>
                        <div class="board__figures">
                            {move || {
                                let t = figures.get();
                                t.rate().map(|rate| view! {
                                    <p class="board__stats">{format!("{}/{} ({rate}%)", t.hits, t.attempts)}</p>
                                })
                            }}
                            <p
                                class="board__time"
                                class:board__time--idle=move || attempt_ms.get() == 0
                                title="Do primeiro ao último golpe da tentativa"
                            >
                                <RollingNumber value=attempt_ms />
                                " ms"
                            </p>
                        </div>
                    </div>
                    </Show>
                </div>

                <Show
                    when=move || !fighting.get()
                    fallback=|| view! {
                        <p class="board__hint">
                            "O app descobre o seu lado pelos comandos e só conta quando você passa do primeiro golpe. \"Saiu\" quer dizer comandos certos: ele não vê se o golpe acertou."
                        </p>
                    }
                >
                    <VersusBar streak=streak p1=p1_hits p2=p2_hits both_sides=by_side won=won />
                </Show>

                <Show when=move || confirming.get()>
                    <ConfirmPanel
                        round=shown_round
                        score=score
                        window=Signal::derive(move || full_steps.with(|st| time_to_decide(&character_id.get(), st)))
                    />
                </Show>

                {move || {
                    let is_modern = !drill_mode.get() && s.control_mode() == sf6_core::progress::ControlMode::Modern;
                    is_modern.then(|| {
                        let combo = current();
                        view! {
                            <div class="training__modern">
                                <p class="page__lede">
                                    <strong>"Moderno: "</strong>
                                    "A leitura automática abaixo ainda usa os botões Clássicos."
                                </p>
                                <InputString
                                    input=combo.input_for(sf6_core::progress::ControlMode::Modern).to_string()
                                    modern=true
                                />
                            </div>
                        }
                    })
                }}

                <ol class="steps" aria-label="Passos do combo">
                    {move || {
                        steps
                            .get()
                            .into_iter()
                            .enumerate()
                            .map(|(i, step)| {
                                let st = move || shown_verdict.with(|v| v.steps.get(i).map(|x| x.status).unwrap_or(StepStatus::Pending));
                                let reason = move || shown_verdict.with(|v| v.steps.get(i).and_then(|x| x.reason.clone()));
                                let hint = move || verdict.with(|v| v.steps.get(i).and_then(|x| x.hint));
                                let wait = move || beats.with(|b| b.iter().skip(1).find(|b| b.step == i).copied());
                                let unread = step.unread_reason();
                                let class = move || {
                                    let mut class = format!("step step--{}", st().id());
                                    let mut mark = |on: bool, name: &str| {
                                        if on {
                                            class.push_str(name);
                                        }
                                    };
                                    let after_focus = i.checked_sub(focus.get());
                                    mark(unread.is_some(), " step--unread");
                                    mark(current_step.get() == Some(i), " step--current");
                                    mark(beam.get() == Some(i), " step--beam");
                                    mark(lit.get() == Some(i), " step--lit");
                                    mark(after_focus == Some(0), " step--focus");
                                    mark(matches!(after_focus, Some(1 | 2)), " step--soon");
                                    class
                                };
                                view! {
                                    <li
                                        class=class
                                        aria-current=move || (current_step.get() == Some(i)).then_some("step")
                                        data-status=move || st().id()
                                    >
                                        <InputString input=step.label.clone() />
                                        {unread.map(|why| {
                                            let label = step.label.clone();
                                            view! {
                                                <button
                                                    type="button"
                                                    class="step__unread"
                                                    aria-label=format!("Não conferido: por que {label} é tracejado")
                                                    title=why
                                                    on:click=move |_| {
                                                        s.drawer.set(Some(Drawer { write: false, unread: Some((label.clone(), why)) }));
                                                    }
                                                >
                                                    <Icon name=IconName::Warning />
                                                </button>
                                            }
                                        })}
                                        <div class="step__meta">
                                            {move || {
                                                let status = st();
                                                let t = status_text(status);
                                                (!t.is_empty()).then(|| view! {
                                                    <span class="step__status">{(status == StepStatus::Ok).then(|| view! { <Tick /> })} {t}</span>
                                                })
                                            }}
                                            {move || {
                                                let Some(gap) = verdict.with(|v| v.steps.get(i).and_then(|x| x.gap)) else {
                                                    // antes de tentar: quanto esperar depois do golpe anterior
                                                    let beat = wait().filter(|_| st() == StepStatus::Pending)?;
                                                    let about = if beat.source == Source::Rough { "~" } else { "" };
                                                    return Some(view! {
                                                        <span class="step__time step__time--wait" title="Frames para esperar depois do golpe anterior">
                                                            {format!("ritmo {about}{}f", beat.frames)}
                                                        </span>
                                                    }
                                                        .into_any());
                                                };
                                                let usual = tempo.with(|t| t.as_ref().and_then(|t| t.gaps.get(i).copied().flatten()));
                                                let before = usual
                                                    .map(|ms| format!(" · seu tempo {}f", frames(ms)))
                                                    .or_else(|| {
                                                        let last = reference.with(|r| r.get(i).copied().flatten())?;
                                                        Some(format!(" · no acerto {}f", frames(last)))
                                                    });
                                                Some(view! {
                                                    <span class="step__time" title="Frames desde o golpe anterior">
                                                        {format!("{}f", frames(gap))}
                                                        {before.map(|b| view! { <span class="step__ref">{b}</span> })}
                                                    </span>
                                                }
                                                    .into_any())
                                            }}
                                        </div>
                                        {move || reason().map(|r| view! { <span class="step__reason">{r}</span> })}
                                        {move || {
                                            let off = paces.with(|p| p.get(i).copied().flatten())?;
                                            Some(view! { <span class="step__pace">{off.text(confirmed())}</span> })
                                        }}
                                        {move || hint().map(|h| view! { <span class="step__pace">{h}</span> })}
                                    </li>
                                }
                            })
                            .collect_view()
                    }}
                </ol>

                <Show when=move || { beats.with(|b| !b.is_empty()) }>
                    <RhythmStrip
                        steps=steps
                        beats=beats
                        played=played
                        offset=offset
                        lit=lit
                        slow=slow
                        key=Signal::derive(move || key_of(Control::Rhythm))
                        on_play=move |()| play_rhythm()
                    />
                </Show>

                <Show when=move || won.get() && !fighting.get()>
                    <p class="board__goal">
                        {move || {
                            let id = current_id.get();
                            let goal_text = if both_sides.get() {
                                format!("{SIDE_GOAL} de cada lado")
                            } else {
                                format!("{GOAL} seguidos")
                            };
                            if drill_mode.get() {
                                let cur = drill_idx.get();
                                let next_idx = (cur + 1) % DRILLS.len();
                                return view! {
                                    {format!("{goal_text}! Movimento limpo. ")}
                                    <button
                                        type="button"
                                        class="btn btn--primary"
                                        on:click=move |_| {
                                            drill_idx.set(next_idx);
                                            restart();
                                        }
                                    >
                                        "Próximo movimento"
                                    </button>
                                }
                                    .into_any();
                            }
                            if piece.get().is_some() {
                                return view! {
                                    {format!("{goal_text}! Trecho dominado. ")}
                                    <button type="button" class="btn btn--primary" on:click=move |_| pick_piece(None)>
                                        "Voltar ao combo inteiro"
                                    </button>
                                }
                                    .into_any();
                            }
                            // o degrau seguinte da escada do lutador, se houver
                            let next = ladder_neighbors(&rungs(), &id).1.map(|c| c.id.clone());
                            if s.is_learned(&id) {
                                view! {
                                    {format!("{goal_text}. Esse combo já está marcado como aprendido.")}
                                    {next
                                        .map(|n| {
                                            view! {
                                                <button type="button" class="btn btn--primary" on:click=move |_| go_to(n.clone())>
                                                    "Próximo combo"
                                                </button>
                                            }
                                        })}
                                }
                                    .into_any()
                            } else {
                                let mark = id.clone();
                                view! {
                                    {format!("{goal_text}! ")}
                                    <button type="button" class="btn btn--primary" on:click=move |_| s.toggle(&mark)>
                                        "Marcar como aprendido"
                                    </button>
                                    {next
                                        .map(|n| {
                                            view! {
                                                <button
                                                    type="button"
                                                    class="btn btn--secondary"
                                                    on:click=move |_| {
                                                        s.toggle(&id);
                                                        go_to(n.clone());
                                                    }
                                                >
                                                    "Marcar e ir para o próximo"
                                                </button>
                                            }
                                        })}
                                }
                                    .into_any()
                            }
                        }}
                    </p>
                </Show>

                <div class="board__actions">
                    {mode_buttons()}
                    <Show when=move || !fighting.get()>
                    <button
                        type="button"
                        class="btn btn--secondary"
                        aria-pressed=move || (!facing_right.get()).to_string()
                        on:click=move |_| flip_side()
                    >
                        {move || side_key().map(|k| view! { <kbd class="btn__key">{k}</kbd> })}
                        "Estou do lado direito"
                    </button>
                    </Show>
                    <button
                        type="button"
                        class="btn btn--secondary"
                        aria-pressed=move || paused.get().to_string()
                        on:click=move |_| toggle_pause()
                    >
                        {move || pause_key().map(|k| view! { <kbd class="btn__key">{k}</kbd> })}
                        "Pausar leitura"
                    </button>
                    <Show when=move || !fighting.get() && !mixing.get() && !confirming.get()>
                        <button
                            type="button"
                            class="btn btn--secondary"
                            aria-pressed=move || both_sides.get().to_string()
                            on:click=move |_| both_sides.update(|b| *b = !*b)
                        >
                            {format!("{SIDE_GOAL} de cada lado")}
                        </button>
                    </Show>
                    <button
                        type="button"
                        class="btn btn--secondary"
                        aria-pressed=move || sound_on.get().to_string()
                        on:click=move |_| toggle_sound()
                    >
                        "Som"
                    </button>
                    <Show when=move || can_confirm.get()>
                        <button
                            type="button"
                            class="btn btn--secondary"
                            title="O combo pegou no jogo: o tempo da última tentativa passa a valer, mesmo que o app tenha reprovado"
                            on:click=move |_| confirm_hit()
                        >
                            {move || key_of(Control::Confirm).map(|k| view! { <kbd class="btn__key">{k}</kbd> })}
                            "Pegou no jogo"
                        </button>
                    </Show>
                    <CompactButton compact=compact />
                    <NotesButton />
                    <button
                        type="button"
                        class="link"
                        on:click=move |_| {
                            reset();
                            if sound_on.get_untracked() {
                                arcade_audio::play(Tone::Miss);
                            }
                        }
                    >
                        "Zerar"
                    </button>
                </div>
            </section>

            // os passos do guia são do menu do Street Fighter 6
            <Show when=move || s.current_game().id == "sf6" && kind.get() == Kind::Combos && !fighting.get()>
                <SetupGuide combo=Signal::derive(current) steps=full_steps />
            </Show>

            <div class="reading">
                <LiveInput held=held socd=socd />
                <InputLog entries=entries />
            </div>

            // a confirmação tem a própria conta, no quadro
            <Show when=move || !confirming.get()>
                <StepAccuracyChart session=shown steps=steps mode=mode offset=offset drill=drill />
            </Show>
            <Show when=move || !drill_mode.get() && !confirming.get()>
                <PracticeHistory
                    practice=practice
                    steps=full_steps
                    key=Signal::derive(move || key_of(Control::Confirm))
                    on_forget=forget_confirmed
                />
            </Show>

            <p class="sources">
                {move || {
                    format!(
                        "Teclado: {}. Controle: {}.",
                        if inputs.global.get() {
                            "lido em qualquer janela, inclusive com o jogo em foco"
                        } else {
                            "só com esta janela em foco"
                        },
                        inputs
                            .pad
                            .get()
                            .map(|p| format!("conectado ({p})"))
                            .unwrap_or_else(|| "nenhum detectado; aperte um botão dele para acordar".to_owned()),
                    )
                }}
            </p>

            <details class="calibrate">
                <summary>"Calibrar teclas e botões"</summary>
                <p class="calibrate__intro">
                    "Use as mesmas teclas que você configurou no jogo. Clique em Trocar e aperte a tecla ou o botão. Cada controle guarda uma tecla e um botão de controle."
                </p>
                <p class="calibrate__intro">
                    "O jogo também recebe o que você aperta. Se for ligar um atalho do app (Treino / Luta, Próximo combo, Zerar...) a um botão do controle, escolha um que não faça nada no jogo."
                </p>
                // monitor ao vivo: mostra o que chega, até o que não está ligado a nada
                <p class="calibrate__live" data-testid="monitor">
                    <span class="calibrate__live-label">"Detectado: "</span>
                    {move || {
                        inputs.raw.get().unwrap_or_else(|| "nada ainda. Aperte uma tecla ou um botão do controle.".to_owned())
                    }}
                </p>
                <div class="calibrate__notices" aria-live="polite">
                    {move || {
                        notice
                            .get()
                            .map(|n| {
                                view! {
                                    <p class="calibrate__notice">
                                        <span>{n.text}</span>
                                        <button type="button" class="link" on:click=undo>"Desfazer"</button>
                                    </p>
                                }
                            })
                    }}
                </div>
                {move || {
                    calibrating
                        .get()
                        .map(|c| {
                            view! {
                                <p class="calibrate__wait" role="alert">
                                    {format!("Aperte a tecla ou o botão de {}. Esc cancela.", control_label(c))}
                                </p>
                            }
                        })
                }}
                <table class="settings calibrate__table">
                    <tbody>
                        {CONTROLS
                            .iter()
                            .map(|&c| {
                                let label = control_label(c);
                                view! {
                                    <tr>
                                        <th scope="row">{label}</th>
                                        <td data-testid=format!("binding-{}", c.id())>
                                            {move || {
                                                let l = bindings.with(|b| b.get(c).iter().map(binding_label).collect::<Vec<_>>().join(" · "));
                                                if l.is_empty() { "Nada".to_owned() } else { l }
                                            }}
                                        </td>
                                        <td>
                                            <button
                                                type="button"
                                                class="link"
                                                aria-label=format!("Trocar {label}")
                                                aria-pressed=move || (calibrating.get() == Some(c)).to_string()
                                                on:click=move |_| calibrating.set(Some(c))
                                            >
                                                "Trocar"
                                            </button>
                                        </td>
                                    </tr>
                                }
                            })
                            .collect_view()}
                    </tbody>
                </table>
                <label class="calibrate__socd">
                    <span>"Cima e baixo apertados juntos"</span>
                    <select on:change=move |e| pick_socd(SocdMode::load(Some(&event_target_value(&e))))>
                        {[(SocdMode::Neutral, "Neutro (como no SF6)"), (SocdMode::UpPriority, "Cima vence")]
                            .into_iter()
                            .map(|(m, label)| {
                                view! { <option value=m.id() prop:selected=move || socd.get() == m>{label}</option> }
                            })
                            .collect_view()}
                    </select>
                </label>
                <CompactLook />
                <button type="button" class="link" on:click=restore_defaults>"Restaurar o padrão"</button>
            </details>

            <CompactHud
                compact=compact
                mode=mode
                actions=move || view! {
                    {mode_buttons()}
                    <HudButton
                        label=Signal::derive(move || with_key("Próximo combo", key_of(Control::Next)))
                        icon=IconName::Next
                        on_click=move |()| next_combo()
                    />
                    <HudButton
                        label=Signal::derive(move || with_key("Zerar", key_of(Control::Reset)))
                        icon=IconName::Reset
                        on_click=move |()| reset()
                    />
                    <Show when=move || can_confirm.get()>
                        <HudButton
                            label=Signal::derive(move || with_key("Pegou no jogo", key_of(Control::Confirm)))
                            icon=IconName::Target
                            on_click=move |()| confirm_hit()
                        />
                    </Show>
                    <Show when=move || { beats.with(|b| !b.is_empty()) }>
                        <HudButton
                            label=Signal::derive(move || with_key("Ouvir o ritmo", key_of(Control::Rhythm)))
                            icon=IconName::Rhythm
                            on_click=move |()| play_rhythm()
                        />
                    </Show>
                    <HudButton label="Som" icon=IconName::Sound pressed=sound_on on_click=move |()| toggle_sound() />
                }
            >
                <Show
                    when=move || !fighting.get()
                    fallback=move || view! {
                        <div class="hud__plate">
                            <div class="hud__now" role="status">
                                {move || {
                                    if paused.get() {
                                        return view! { <p class="hud__flash">"Leitura pausada"</p> }.into_any();
                                    }
                                    match flash.get() {
                                        Some(f) => view! {
                                            <p class="hud__flash" class:hud__flash--ok=f.success class:hud__flash--fail=!f.success>
                                                {f.success.then(|| view! { <Tick /> })}
                                                {f.text}
                                            </p>
                                        }
                                            .into_any(),
                                        None => view! { <HudSteps steps=steps status=hud_status focus=hud_focus /> }.into_any(),
                                    }
                                }}
                            </div>
                            <p class="hud__tally" data-testid="hud-tally">{tally}</p>
                        </div>
                    }
                >
                    <div class="hud__plate">
                        <div class="hud__row">
                            <p class="hud__side" class:hud__side--p2=move || !facing_right.get()>
                                {move || if facing_right.get() { "P1" } else { "P2" }}
                            </p>
                            <p class="hud__count" class:hud__count--ok=move || hud_line.with(|l| l.0 == "ok")>
                                {move || {
                                    if by_side.get() {
                                        view! {
                                            <strong>{move || format!("{}·{}", p1_hits.get(), p2_hits.get())}</strong>
                                            <span>"P1 · P2"</span>
                                        }
                                            .into_any()
                                    } else {
                                        view! {
                                            <strong data-testid="hud-streak">{streak}</strong>
                                            <span>"seguidos"</span>
                                        }
                                            .into_any()
                                    }
                                }}
                            </p>
                            <HudSteps steps=steps status=hud_status focus=hud_focus />
                        </div>
                        <p role="status" class=move || format!("hud__line hud__line--{}", hud_line.with(|l| l.0))>
                            {move || hud_line.with(|l| l.1.clone())}
                        </p>
                    </div>
                </Show>
            </CompactHud>
        </div>
    }
}
