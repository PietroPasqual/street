//! O Treino: lê o que a pessoa aperta, julga contra o combo aberto e mostra onde ele quebrou.
mod calibration;
mod rhythm;
mod session_panel;
mod state;

use std::collections::BTreeSet;
use std::rc::Rc;
use std::time::Duration;

use leptos::html;
use leptos::prelude::*;
use sf6_core::confirm::{Outcome, Round, Score, decision, review, signal_after, time_to_decide};
use sf6_core::data::{Character, Combo, Situation, situation_label};
use sf6_core::filters::{by_difficulty, ladder, ladder_neighbors};
use sf6_core::history::{Pace, Tempo, pace, simulated, timed};
use sf6_core::hud::Mode;
use sf6_core::input::bindings::Binding;
use sf6_core::input::direction::SocdMode;
use sf6_core::input::fight::judge_fight;
use sf6_core::input::judge::{Break, StepStatus, judge, short_reason};
use sf6_core::input::layout::Layout;
use sf6_core::input::log::{FRAME_MS, frames};
use sf6_core::input::recorder::{Recorder, SIMULTANEOUS_MS};
use sf6_core::input::types::{Control, Entry, InputEvent};
use sf6_core::mix::{MIN_COMBOS, Mix, draw, known};
use sf6_core::piece::{self, Piece, around, cut, pieces};
use sf6_core::review::{DrillTarget, FightLog};
use sf6_core::rhythm::Source;
use sf6_core::session::{Session, Side, Tally};
use sf6_core::tones::Tone;

use self::calibration::{Calibration, CalibrationPanel};
use self::rhythm::{Metronome, beats_of};
use self::session_panel::{SessionPanel, Sources};
use self::state::*;
use crate::arcade_audio;
use crate::components::character_options::CharacterOptions;
use crate::components::compact_button::{Compact, CompactButton, CompactHud, HudButton};
use crate::components::confirm_panel::ConfirmPanel;
use crate::components::fight_review::{FightDiary, FightReview};
use crate::components::icon::{Icon, IconName, Tick};
use crate::components::input_log::InputLog;
use crate::components::input_string::InputString;
use crate::components::ladder_nav::LadderNav;
use crate::components::live_input::LiveInput;
use crate::components::notes::NotesButton;
use crate::components::rhythm_strip::RhythmStrip;
use crate::components::rolling_number::RollingNumber;
use crate::components::setup_guide::SetupGuide;
use crate::components::step_accuracy_chart::Drill;
use crate::components::training_hud::HudSteps;
use crate::components::versus_bar::{GOAL, SIDE_GOAL, VersusBar};
use crate::idle::Idle;
use crate::input::{now, use_inputs};
use crate::state::{Drawer, InView, Recording, today, use_app};
use crate::storage;

const TICK_MS: u64 = 150;
/// Quando o último aperto já pode ser julgado: passada a espera por um segundo botão.
const SETTLE_MS: u64 = SIMULTANEOUS_MS as u64 + 4;

/// Até quantas letras o motivo do erro cabe inteiro na janela compacta de Treino.
const LINE_CHARS: usize = 62;
/// Nos combos misturados, o tempo para ver o resultado antes de o combo trocar.
const SWAP_MS: u64 = 900;

#[component]
pub fn Training(initial_combo: Option<String>) -> impl IntoView {
    let s = use_app();
    // trocar de jogo sai do Treino: aqui dentro o jogo é sempre o mesmo
    let layout = untrack(|| s.layout());
    let content = untrack(|| s.content());
    let character = move |id: &str| fighter_of(content, id);
    let drills = drills(layout);
    let (first_char, first_combo) = first_combo(s, initial_combo.as_deref());
    let character_id = RwSignal::new(first_char);
    let combo_id = RwSignal::new(first_combo);
    // só os combos de uma situação; sem ela, a escada inteira
    let situation = RwSignal::new(None::<Situation>);
    let calibration = Calibration::load(layout, s.keys);
    let bindings = calibration.bindings;
    let facing_right = RwSignal::new(true);
    let paused = RwSignal::new(false);
    let entries = RwSignal::new(Vec::<Entry>::new());
    let clock = RwSignal::new(now());
    let streak = RwSignal::new(0u32);
    let sound = RwSignal::new(false);
    let both_sides = RwSignal::new(false);
    let kind = RwSignal::new(Kind::Combos);
    let drill_mode = Memo::new(move |_| kind.get() == Kind::Drills);
    let drill_idx = RwSignal::new(0usize);
    let socd = RwSignal::new(layout.load_socd(storage::get(layout.socd_key()).as_deref()));
    let recorder = StoredValue::new(Recorder::new(true));
    recorder.update_value(|r| {
        r.set_layout(layout);
        r.set_socd(socd.get_untracked());
    });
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
    // na luta nada soa, com o som ligado ou não
    let sound_on = Memo::new(move |_| sound.get() && !fighting.get());

    let current = move || combo_of(s, character(&character_id.get()), &combo_id.get());
    let current_id = Memo::new(move |_| current().id.clone());
    // no treino de confirmação só entram os combos que têm um cancelamento para decidir
    let rungs_of = move |fighter: &'static Character, situation: Option<Situation>| {
        let mut list = ladder(s.combos_of(fighter), situation);
        if kind.get() == Kind::Confirm {
            list.retain(|c| decision(&layout.parse(fighter, &c.input)).is_some());
        }
        list
    };
    let rungs = move || rungs_of(character(&character_id.get()), situation.get());
    let full_steps = Memo::new(move |_| {
        if drill_mode.get() {
            layout.parse_plain(drills[drill_idx.get()].2)
        } else {
            let mut steps = layout.parse(character(&character_id.get()), &current().input);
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
    // na luta os passos ficam neutros: o app só grava
    let verdict = Memo::new(move |_| {
        steps.with(|st| {
            if fighting.get() { judge(st, &[], None) } else { entries.with(|en| judge(st, en, Some(clock.get()))) }
        })
    });
    let fight = Memo::new(move |_| {
        fighting.get().then(|| steps.with(|st| entries.with(|en| judge_fight(st, en, Some(clock.get())))))
    });
    // o que já aconteceu com este combo, por lado da tela e por passo; zera junto com a série
    let session = RwSignal::new(Session::new(&train_steps.get_untracked()));
    // a luta tem a própria conta, que só aparece na revisão
    let new_recording = move || {
        untrack(|| Recording {
            combo_id: current_id.get(),
            log: FightLog::new(now()),
            session: Session::new(&full_steps.get()),
        })
    };
    let recording = RwSignal::new(new_recording());
    let recorded = Memo::new(move |_| recording.with(|r| r.log.total().attempts));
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
        full_steps
            .with(|st| beats_of(&character_id.get(), st, practice.with(|p| p.tempo(st.len())).as_ref(), piece.get()))
    });
    let metronome = Metronome::new();
    // na revisão, só o som: o quadro pode estar em outro combo
    let review_metronome = Metronome::new();
    let play_rhythm = move || {
        if fighting.get_untracked() {
            return;
        }
        if !metronome.play(&beats.get_untracked()) {
            s.toasts.failed("Este treino não tem um ritmo para ouvir.");
        }
    };
    let lit = metronome.lit;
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

    // quem sai do combo e volta encontra ele inteiro; o trecho que a revisão abriu já é do combo novo
    Effect::new(move |_| {
        let id = current_id.get();
        if chosen_piece.with_untracked(|p| p.as_ref().is_some_and(|(own, _)| *own != id)) {
            chosen_piece.set(None);
        }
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
        round.set(None);
        swapped.set(None);
        refresh_tempo();
    };
    // zera a conta do modo que está à vista
    let reset = move || {
        idle.wake();
        clear_reading();
        if fighting.get_untracked() {
            recording.set(new_recording());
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
        metronome.stop();
        streak.set(0);
        score.set(Score::default());
        session.set(Session::new(&train_steps.get_untracked()));
        recording.set(new_recording());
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
        // a gravação é de um combo só: trocar no meio da luta a perderia
        if fighting.get_untracked() && recorded.get_untracked() > 0 {
            return;
        }
        if drill_mode.get_untracked() {
            drill_idx.update(|i| *i = (*i + 1) % drills.len());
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
        if to != Kind::Combos {
            // a luta lê um combo inteiro, no jogo de verdade
            s.hud.update(|h| h.mode = Mode::Train);
        }
        if to == Kind::Confirm {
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
        let whole = kind.get() == Kind::Combos && !mixing.get() && piece.get().is_none();
        whole.then(|| Drill {
            allowed: Callback::new(move |i| full_steps.with(|st| around(st, i)).is_some()),
            start: Callback::new(move |i| {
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
    let switch_mode = move |to: Mode| {
        if to == Mode::Fight && drill_mode.get_untracked() {
            pick_kind(Kind::Combos);
        }
        s.hud.update(|h| h.mode = to);
    };
    // na luta a leitura é gravada como quem olha para a direita: o juiz descobre o lado sozinho
    Effect::new(move |_| {
        let right = fighting.get() || facing_right.get_untracked();
        recorder.update_value(|r| r.set_facing(right, now()));
        clear_reading();
    });
    // a luta gravada só vira revisão se tiver o que rever; a anterior espera a seguinte
    let archive = move || {
        let done = recording.get_untracked();
        let any = !done.log.is_empty();
        if any {
            s.review.set(Some(done));
        }
        any
    };
    Effect::new(move |before: Option<bool>| {
        let on = fighting.get();
        if on {
            // o ritmo pedido antes não toca por cima da luta
            metronome.stop();
            review_metronome.stop();
            recording.set(new_recording());
        } else if before == Some(true) && archive() && compact.on.get_untracked() {
            compact.say("Revisão da luta pronta: volte ao tamanho normal para ver.".to_owned(), false);
        }
        on
    });
    // sair do Treino no meio da luta também encerra a gravação
    on_cleanup(move || {
        if fighting.get_untracked() && archive() {
            s.hud.update(|h| h.mode = Mode::Train);
        }
    });
    let review = NodeRef::<html::Section>::new();
    let finish = move || {
        let any = recorded.get_untracked() > 0;
        compact.on.set(false);
        switch_mode(Mode::Train);
        if !any {
            let why = "Nenhum combo passou do primeiro golpe nesta gravação.";
            return s.toasts.done("Nada para revisar", Some(why.to_owned()));
        }
        request_animation_frame(move || {
            if let Some(Some(review)) = review.try_get_untracked() {
                let _ = review.focus();
            }
        });
    };
    let toggle_sound = move || {
        sound.update(|on| *on = !*on);
        // ligar já toca o clique: a pessoa ouve o que escolheu e o navegador libera o som
        if sound_on.get_untracked() {
            arcade_audio::play(Tone::Step);
        }
    };
    let face = move |right: bool| {
        facing_right.set(right);
        recorder.update_value(|r| r.set_facing(right, now()));
        // o que foi feito olhando para o outro lado não faz parte da tentativa seguinte
        clear_reading();
    };
    let flip_side = move || {
        if !fighting.get_untracked() {
            face(!facing_right.get_untracked());
        }
    };
    // da revisão para o quadro: o combo da luta, no trecho e no lado em que ele quebrou
    let drill_from_review = move |fighter: &'static Character, combo: &'static Combo, to: DrillTarget| {
        mixing.set(false);
        kind.set(Kind::Combos);
        situation.set(None);
        character_id.set(fighter.id.clone());
        combo_id.set(combo.id.clone());
        if let Some(side) = to.side {
            face(side == Side::P1);
        }
        pick_piece(full_steps.with_untracked(|st| around(st, to.step)));
        if let Some(board) = board.get_untracked() {
            board.scroll_into_view();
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
        storage::set(layout.socd_key(), mode.id());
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
        if e.down && !layout.presses(e.control).is_empty() {
            set_timeout(
                move || {
                    // a pessoa pode ter saído do Treino nesse meio-tempo
                    let _ = clock.try_set(now());
                },
                Duration::from_millis(SETTLE_MS),
            );
        }
    });
    let on_capture = Rc::new(move |b: Option<Binding>| calibration.capture(b));
    let inputs = use_inputs(bindings, calibration.waiting, calibration.sticks, on_event, on_capture);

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

    // na luta: guarda cada tentativa, sem mostrar nem tocar nada
    Effect::new(move |_| {
        fight.with(|f| {
            let Some(f) = f else { return };
            let last = counted.get_value();
            let fresh: Vec<_> = f.attempts.iter().filter(|a| last.is_none_or(|t| a.attempt.started_at > t)).collect();
            let Some(newest) = fresh.iter().map(|a| a.attempt.started_at).reduce(f64::max) else { return };
            counted.set_value(Some(newest));
            let steps = full_steps.get_untracked();
            recording.update(|r| {
                for a in &fresh {
                    r.session.record(a.side, &a.attempt);
                    r.log.record(&steps, a);
                }
            });
            let id = current_id.get_untracked();
            s.history.update(|h| {
                fresh.iter().for_each(|a| h.record(&id, today(), Mode::Fight, a.attempt.success, 0));
            });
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
            if paused.get() || v.done || fighting.get() {
                return None;
            }
            Some(v.steps.iter().position(|x| x.status == StepStatus::Pending).unwrap_or(0))
        })
    });
    // onde o feixe corre: no passo da vez ou, com a tentativa encerrada, no passo que abre a próxima
    let beam = Memo::new(move |_| {
        let opening = verdict.with(|v| v.steps.iter().position(|x| x.status != StepStatus::Skip).unwrap_or(0));
        current_step.get().or((!paused.get() && !fighting.get()).then_some(opening))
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
        let called = shown_round.with(|r| r.and_then(|r| r.signal_at).is_some());
        verdict.with(|v| (v.started_at.map(f64::to_bits), v.done, paused.get(), called))
    });
    let status = Memo::new(move |_| {
        if fighting.get() && !paused.get() {
            return "Gravando a luta.".to_owned();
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
            return drills[drill_idx.get()].1.to_owned();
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
    let hud_focus = Memo::new(move |_| lit.get().unwrap_or_else(|| focus.get()));
    let moments = move || match recorded.get() {
        1 => "1 momento".to_owned(),
        n => format!("{n} momentos"),
    };
    let mode_buttons = move || {
        view! {
            <div class="segmented modes" role="group" aria-label="Modo da leitura">
                {[Mode::Train, Mode::Fight]
                    .map(|m| {
                        view! {
                            <button
                                type="button"
                                aria-pressed=move || (mode.get() == m).to_string()
                                data-tip=move || with_key("Treino / Luta", key_of(Control::Mode))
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

            {move || {
                let done = s.review.get().filter(|_| !fighting.get())?;
                let (fighter, combo) = s.find_combo(&done.combo_id)?;
                let own_beats = move |i: usize| {
                    let st = layout.parse(fighter, &combo.input);
                    let tempo = s.history.with_untracked(|h| h.practice(&combo.id)?.tempo(st.len()));
                    beats_of(&fighter.id, &st, tempo.as_ref(), around(&st, i))
                };
                Some(view! {
                    <FightReview
                        recording=done
                        fighter=fighter
                        combo=combo
                        section=review
                        on_drill=move |to| drill_from_review(fighter, combo, to)
                        can_listen=move |i| { own_beats(i).len() > 1 }
                        on_listen=move |i| {
                            review_metronome.play(&own_beats(i));
                        }
                    />
                })
            }}

            // a gravação é de um combo só: para trocar, encerre ou descarte
            <form
                class="filters training__pick"
                inert=move || { fighting.get() && recorded.get() > 0 }
                on:submit=|e| e.prevent_default()
            >
                <div class="segmented" role="group" aria-label="Modo de treino">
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
                    // no Tekken a notação não diz o que cancela o quê: não há onde decidir
                    {(layout != Layout::Tekken)
                        .then(|| {
                            view! {
                                <button
                                    type="button"
                                    aria-pressed=move || (kind.get() == Kind::Confirm).to_string()
                                    data-tip="Terminar o combo no acerto e segurar na defesa"
                                    on:click=move |_| pick_kind(Kind::Confirm)
                                >
                                    "Confirmação"
                                </button>
                            }
                        })}
                </div>
                {move || {
                    if drill_mode.get() {
                        view! {
                            <label>
                                <span>"Movimento"</span>
                                <select on:change=move |e| {
                                    if let Ok(i) = event_target_value(&e).parse::<usize>() {
                                        drill_idx.set(i.min(drills.len() - 1));
                                        restart();
                                    }
                                }>
                                    {drills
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
                                <select class="fighters" on:change=move |e| {
                                    let next = character(&event_target_value(&e));
                                    character_id.set(next.id.clone());
                                    if let Some(easiest) = by_difficulty(&next.combos).first() {
                                        combo_id.set(easiest.id.clone());
                                    }
                                    restart();
                                    // nem todo lutador tem combo de toda situação
                                    let none = untrack(rungs).is_empty();
                                    pick_situation(situation.get_untracked().filter(|_| !none));
                                }>
                                    <CharacterOptions
                                        characters=with_combos(content).collect()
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
                            <label class="training__combo">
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
                                    data-tip="Sorteia entre os combos que você já sabe e troca a cada acerto ou a cada dois erros seguidos"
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

            <div class="training__stage">
            <div class="training__combo">
            <section class=move || format!("board board--{}", tone()) aria-label="Combo em treino" node_ref=board>
                <div class="board__top">
                    <div class="board__now">
                        <Show when=move || !fighting.get()>
                        <p
                            class="board__side"
                            class:board__side--p2=move || !facing_right.get()
                            data-tip=move || if facing_right.get() { "Você está do lado esquerdo da tela" } else { "Você está do lado direito da tela" }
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
                            <p class="board__tally" data-testid="tally">{moments}</p>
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
                                data-tip="Do primeiro ao último golpe da tentativa"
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
                            "Durante a luta o app só grava os seus comandos: sem som, sem dica e sem dizer o que saiu. Ele descobre o seu lado sozinho e guarda um momento quando você passa do primeiro golpe. Para trocar de combo, encerre a gravação."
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
                                    <strong>{format!("{}: ", s.current_game().modern_label)}</strong>
                                    {if layout == Layout::Sf6 {
                                        "A leitura automática abaixo ainda usa os botões Clássicos."
                                    } else {
                                        "A leitura automática abaixo ainda usa os botões do controle CLASSIC."
                                    }}
                                </p>
                                {match combo.modern_gap(s.current_game().modern_label) {
                                    Some(gap) => view! { <p class="combo__gap">{gap}</p> }.into_any(),
                                    None => {
                                        let input = combo.input_for(sf6_core::progress::ControlMode::Modern).to_string();
                                        view! { <InputString input=input modern=true /> }.into_any()
                                    }
                                }}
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
                                    mark(after_focus == Some(0) && !fighting.get(), " step--focus");
                                    mark(matches!(after_focus, Some(1 | 2)) && !fighting.get(), " step--soon");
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
                                                    data-tip=why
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
                                                        <span class="step__time step__time--wait" data-tip="Frames para esperar depois do golpe anterior">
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
                                                    <span class="step__time" data-tip="Frames desde o golpe anterior">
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
                        slow=metronome.slow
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
                                let next_idx = (cur + 1) % drills.len();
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
                    <Show
                        when=move || !fighting.get()
                        fallback=move || view! {
                            <button type="button" class="btn btn--primary" on:click=move |_| finish()>"Encerrar e revisar"</button>
                        }
                    >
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
                    <Show when=move || !fighting.get()>
                        <button
                            type="button"
                            class="btn btn--secondary"
                            aria-pressed=move || sound_on.get().to_string()
                            on:click=move |_| toggle_sound()
                        >
                            "Som"
                        </button>
                    </Show>
                    <Show when=move || can_confirm.get()>
                        <button
                            type="button"
                            class="btn btn--secondary"
                            data-tip="O combo pegou no jogo: o tempo da última tentativa passa a valer, mesmo que o app tenha reprovado"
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
                        {move || if fighting.get() { "Descartar a gravação" } else { "Zerar" }}
                    </button>
                </div>
            </section>

            // os passos do guia são do menu do Street Fighter 6
            <Show when=move || layout == Layout::Sf6 && kind.get() == Kind::Combos && !fighting.get()>
                <SetupGuide combo=Signal::derive(current) steps=full_steps />
            </Show>
            </div>

            <div class="reading">
                <LiveInput held=held socd=socd layout=layout />
                <InputLog entries=entries layout=layout />
            </div>
            </div>

            <div class="training__more">
            <SessionPanel
                session=session
                steps=steps
                full_steps=full_steps
                offset=offset
                drill=drill
                practice=practice
                show_session=Signal::derive(move || !confirming.get() && !fighting.get())
                show_history=Signal::derive(move || !drill_mode.get() && !confirming.get() && !fighting.get())
                confirm_key=Signal::derive(move || key_of(Control::Confirm))
                on_forget=forget_confirmed
            />
            <Show when=move || !fighting.get()>
                <FightDiary />
            </Show>
            </div>
            <Sources inputs=inputs />

            <CalibrationPanel
                calibration=calibration
                raw=inputs.raw
                socd=socd
                on_socd=move |mode| pick_socd(mode)
            />

            <CompactHud
                compact=compact
                mode=mode
                actions=move || view! {
                    <Show
                        when=move || !fighting.get()
                        fallback=move || view! {
                            <HudButton label="Encerrar e revisar" icon=IconName::Stop on_click=move |()| finish() />
                            <HudButton
                                label=Signal::derive(move || with_key("Descartar a gravação", key_of(Control::Reset)))
                                icon=IconName::Reset
                                on_click=move |()| reset()
                            />
                        }
                    >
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
                    </Show>
                }
            >
                <Show
                    when=move || !fighting.get()
                    fallback=move || view! {
                        // sem role="status": nada aqui pode falar no meio da luta
                        <p class="hud__plate hud__rec" class:hud__rec--off=move || paused.get() data-testid="hud-rec">
                            {move || if paused.get() { "Leitura pausada".to_owned() } else { format!("Gravando · {}", moments()) }}
                        </p>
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
