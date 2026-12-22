use std::collections::BTreeSet;
use std::rc::Rc;
use std::time::Duration;

use leptos::prelude::*;
use sf6_core::data::{Character, Combo, characters};
use sf6_core::filters::{by_difficulty, ladder_neighbors};
use sf6_core::input::bindings::{
    BINDINGS_KEY, Binding, Bindings, CONTROLS, binding_label, binding_owners, default_bindings, load_bindings,
    save_bindings, set_binding,
};
use sf6_core::input::combo::parse_combo;
use sf6_core::input::direction::{SOCD_KEY, SocdMode};
use sf6_core::input::judge::{StepStatus, judge};
use sf6_core::input::log::frames;
use sf6_core::input::recorder::{Recorder, SIMULTANEOUS_MS};
use sf6_core::input::types::{Control, Entry, InputEvent};

use crate::components::character_options::CharacterOptions;
use crate::components::compact_button::CompactButton;
use crate::components::input_log::InputLog;
use crate::components::input_string::InputString;
use crate::components::ladder_nav::LadderNav;
use crate::components::live_input::LiveInput;
use crate::input::{now, use_inputs};
use crate::state::use_app;
use crate::storage;

const GOAL: u32 = 10;
const SIDE_GOAL: u32 = 5;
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

/// Bip curto via Web Audio API reutilizando um único AudioContext (evita vazamento no WebView2).
fn play_beep(ok: bool) {
    thread_local! {
        static AUDIO_CTX: std::cell::RefCell<Option<wasm_bindgen::JsValue>> = const { std::cell::RefCell::new(None) };
    }
    let ctx = AUDIO_CTX.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.is_none() {
            let win = web_sys::window()?;
            let ctor = js_sys::Reflect::get(&win, &"AudioContext".into())
                .or_else(|_| js_sys::Reflect::get(&win, &"webkitAudioContext".into()))
                .ok()?;
            let ctor = wasm_bindgen::JsCast::dyn_into::<js_sys::Function>(ctor).ok()?;
            let created = js_sys::Reflect::construct(&ctor, &js_sys::Array::new()).ok()?;
            *slot = Some(created);
        }
        slot.clone()
    });
    let Some(ctx) = ctx else { return };
    if js_sys::Reflect::get(&ctx, &"state".into()).ok().and_then(|v| v.as_string()).as_deref() == Some("suspended")
        && let Ok(resume) = js_sys::Reflect::get(&ctx, &"resume".into())
        && let Ok(resume) = wasm_bindgen::JsCast::dyn_into::<js_sys::Function>(resume)
    {
        let _ = resume.call0(&ctx);
    }
    let Ok(create_osc) = js_sys::Reflect::get(&ctx, &"createOscillator".into()) else { return };
    let Ok(create_osc) = wasm_bindgen::JsCast::dyn_into::<js_sys::Function>(create_osc) else { return };
    let Ok(osc) = create_osc.call0(&ctx) else { return };
    let Ok(create_gain) = js_sys::Reflect::get(&ctx, &"createGain".into()) else { return };
    let Ok(create_gain) = wasm_bindgen::JsCast::dyn_into::<js_sys::Function>(create_gain) else { return };
    let Ok(gain) = create_gain.call0(&ctx) else { return };
    if let Ok(freq) = js_sys::Reflect::get(&osc, &"frequency".into()) {
        let _ = js_sys::Reflect::set(&freq, &"value".into(), &(if ok { 660.0 } else { 220.0 }).into());
    }
    if let Ok(g) = js_sys::Reflect::get(&gain, &"gain".into()) {
        let _ = js_sys::Reflect::set(&g, &"value".into(), &0.08_f64.into());
    }
    let Ok(dest) = js_sys::Reflect::get(&ctx, &"destination".into()) else { return };
    let _ = js_sys::Reflect::get(&osc, &"connect".into())
        .ok()
        .and_then(|f| wasm_bindgen::JsCast::dyn_into::<js_sys::Function>(f).ok())
        .and_then(|f| f.call1(&osc, &gain).ok());
    let _ = js_sys::Reflect::get(&gain, &"connect".into())
        .ok()
        .and_then(|f| wasm_bindgen::JsCast::dyn_into::<js_sys::Function>(f).ok())
        .and_then(|f| f.call1(&gain, &dest).ok());
    let now_t = js_sys::Reflect::get(&ctx, &"currentTime".into()).ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
    let _ = js_sys::Reflect::get(&osc, &"start".into())
        .ok()
        .and_then(|f| wasm_bindgen::JsCast::dyn_into::<js_sys::Function>(f).ok())
        .and_then(|f| f.call1(&osc, &now_t.into()).ok());
    let dur = if ok { 0.09 } else { 0.12 };
    let _ = js_sys::Reflect::get(&osc, &"stop".into())
        .ok()
        .and_then(|f| wasm_bindgen::JsCast::dyn_into::<js_sys::Function>(f).ok())
        .and_then(|f| f.call1(&osc, &(now_t + dur).into()).ok());
}

/// No modo faixa, mantém o passo atual visível na rolagem horizontal.
fn scroll_current_step() {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else { return };
    let Ok(Some(el)) = doc.query_selector(".compact--strip .step--current") else { return };
    let Ok(f) = js_sys::Reflect::get(&el, &"scrollIntoView".into()) else { return };
    let Ok(f) = wasm_bindgen::JsCast::dyn_into::<js_sys::Function>(f) else { return };
    let opts = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&opts, &"inline".into(), &"center".into());
    let _ = js_sys::Reflect::set(&opts, &"block".into(), &"nearest".into());
    let _ = f.call1(&el, &opts);
}
/// Quanto tempo o aviso da calibração (com o "Desfazer") fica na tela.
const NOTICE_MS: u64 = 10_000;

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

fn save(b: &Bindings) {
    storage::set(BINDINGS_KEY, &save_bindings(b));
}

#[component]
pub fn Training(initial_combo: Option<String>) -> impl IntoView {
    let s = use_app();
    let (first_char, first_combo) = find_combo(initial_combo.as_deref());
    let character_id = RwSignal::new(first_char);
    let combo_id = RwSignal::new(first_combo);
    let bindings = RwSignal::new(load_bindings(storage::get(BINDINGS_KEY).as_deref()));
    let facing_right = RwSignal::new(true);
    let paused = RwSignal::new(false);
    let calibrating = RwSignal::new(None::<Control>);
    let entries = RwSignal::new(Vec::<Entry>::new());
    let clock = RwSignal::new(now());
    let streak = RwSignal::new(0u32);
    let hits = RwSignal::new(0u32);
    let attempts = RwSignal::new(0u32);
    let hits_right = RwSignal::new(0u32);
    let hits_left = RwSignal::new(0u32);
    let sound_on = RwSignal::new(false);
    let both_sides = RwSignal::new(false);
    let drill_mode = RwSignal::new(false);
    let drill_idx = RwSignal::new(0usize);
    let socd = RwSignal::new(SocdMode::load(storage::get(SOCD_KEY).as_deref()));
    let recorder = StoredValue::new(Recorder::new(true));
    recorder.update_value(|r| r.set_socd(socd.get_untracked()));
    // o que está apertado agora, para o painel ao vivo (vale também na pausa)
    let held = RwSignal::new(BTreeSet::<Control>::new());
    // tempos do último acerto, para comparar o ritmo da tentativa seguinte
    let reference = RwSignal::new(Vec::<Option<f64>>::new());
    let last_hit = StoredValue::new(None::<Vec<Option<f64>>>);
    let counted = StoredValue::new(None::<f64>);

    let current = move || combo_of(character(&character_id.get()), &combo_id.get());
    let current_id = Memo::new(move |_| current().id.clone());
    let steps = Memo::new(move |_| {
        if drill_mode.get() { parse_combo(DRILLS[drill_idx.get()].2) } else { parse_combo(&current().input) }
    });
    let verdict = Memo::new(move |_| steps.with(|st| entries.with(|en| judge(st, en, Some(clock.get())))));

    // da próxima vez, o Treino abre neste combo (só no modo de combos)
    Effect::new(move |_| {
        if !drill_mode.get() {
            s.set_last_combo(&current_id.get());
        }
    });

    let restart = move || {
        // quem zera segurando uma direção continua com ela (e com a carga)
        recorder.update_value(|r| {
            r.reset();
            r.sync();
        });
        counted.set_value(None);
        entries.set(recorder.with_value(|r| r.entries().to_vec()));
        reference.set(Vec::new());
        last_hit.set_value(None);
        streak.set(0);
        hits.set(0);
        attempts.set(0);
        hits_right.set(0);
        hits_left.set(0);
    };
    let go_to = move |id: String| {
        combo_id.set(id);
        restart();
    };
    let flip_side = move || {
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
        held.update(|h| {
            if e.down {
                h.insert(e.control);
            } else {
                h.remove(&e.control);
            }
        });
        match e.control {
            Control::Pause => {
                if e.down {
                    toggle_pause();
                }
                return;
            }
            Control::Side => {
                if e.down {
                    flip_side();
                }
                return;
            }
            _ => {}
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
        if e.down && e.control.button().is_some() {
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
                if notice.with_untracked(|n| n.as_ref().map(|n| n.id)) == Some(id) {
                    notice.set(None);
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
    let running = Memo::new(move |_| verdict.with(|v| v.started_at.is_some() && !v.done));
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

    // cada tentativa terminada conta uma vez
    Effect::new(move |_| {
        verdict.with(|v| {
            // inclui a tentativa que quebrou num aperto que já abriu a seguinte
            let fresh = v.finished.iter().filter(|a| counted.get_value().is_none_or(|last| a.started_at > last));
            for a in fresh.copied().collect::<Vec<_>>() {
                counted.set_value(Some(a.started_at));
                let ok = a.success;
                attempts.update(|n| *n += 1);
                if ok {
                    hits.update(|h| *h += 1);
                    if facing_right.get_untracked() {
                        hits_right.update(|n| *n += 1);
                    } else {
                        hits_left.update(|n| *n += 1);
                    }
                }
                streak.update(|s| *s = if ok { *s + 1 } else { 0 });
                if sound_on.get_untracked() {
                    play_beep(ok);
                }
            }
            // só ao começar outra tentativa o acerto anterior vira a referência
            if !v.success {
                if let Some(gaps) = last_hit.get_value() {
                    reference.set(gaps);
                    last_hit.set_value(None);
                }
            } else {
                last_hit.set_value(Some(v.steps.iter().map(|s| s.gap).collect()));
            }
        });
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

    // o golpe que o jogador deve fazer agora: o primeiro passo ainda em aberto de uma tentativa viva
    let current_step = Memo::new(move |_| {
        verdict.with(|v| {
            if paused.get() || v.done {
                return None;
            }
            Some(v.steps.iter().position(|x| x.status == StepStatus::Pending).unwrap_or(0))
        })
    });
    Effect::new(move |_| {
        if current_step.get().is_some() {
            scroll_current_step();
        }
    });

    let status_key = Memo::new(move |_| verdict.with(|v| (v.started_at.map(f64::to_bits), v.done, paused.get())));
    let status = Memo::new(move |_| {
        verdict.with(|v| {
            if paused.get() {
                "Leitura pausada.".to_owned()
            } else if v.started_at.is_none() {
                "Faça o combo.".to_owned()
            } else if v.done && v.success {
                "Acertou!".to_owned()
            } else if v.done {
                let reason = v.steps.iter().find(|s| s.status == StepStatus::Fail).and_then(|s| s.reason.clone());
                format!("Errou: {}", reason.unwrap_or_else(|| "tente de novo.".to_owned()))
            } else {
                match &v.restarted_after {
                    Some(why) => format!("Recomeçou. Antes: {why}"),
                    None => "Continue…".to_owned(),
                }
            }
        })
    });
    let tone = move || {
        verdict.with(|v| {
            if paused.get() {
                "paused"
            } else if !v.done {
                "idle"
            } else if v.success {
                "ok"
            } else {
                "fail"
            }
        })
    };
    let side_key = move || bindings.with(|b| shortcut(b, Control::Side));
    let pause_key = move || bindings.with(|b| shortcut(b, Control::Pause));

    view! {
        <div class="page training">
            <header class="page__header training__header">
                <h1>"Treino"</h1>
                <p class="page__lede">
                    "Escolha um combo e faça no jogo. O app lê o seu teclado ou controle (não o jogo) e mostra onde o combo quebrou."
                </p>
            </header>

            <form class="filters training__pick" on:submit=|e| e.prevent_default()>
                <div class="segmented" role="group" aria-label="Modo de treino">
                    <button
                        type="button"
                        aria-pressed=move || (!drill_mode.get()).to_string()
                        on:click=move |_| {
                            drill_mode.set(false);
                            restart();
                        }
                    >
                        "Combos"
                    </button>
                    <button
                        type="button"
                        aria-pressed=move || drill_mode.get().to_string()
                        on:click=move |_| {
                            drill_mode.set(true);
                            restart();
                        }
                    >
                        "Movimentos"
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
                                }>
                                    <CharacterOptions
                                        characters=with_combos().collect()
                                        selected=Signal::derive(move || character(&character_id.get()).id.clone())
                                    />
                                </select>
                            </label>
                            <label>
                                <span>"Combo"</span>
                                <select on:change=move |e| {
                                    combo_id.set(event_target_value(&e));
                                    restart();
                                }>
                                    {move || {
                                        by_difficulty(&character(&character_id.get()).combos)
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
                                character=Signal::derive(move || character(&character_id.get()))
                                combo_id=current_id
                                on_pick=move |id| go_to(id)
                            />
                        }
                            .into_any()
                    }
                }}
            </form>

            <section class=move || format!("board board--{}", tone()) aria-label="Combo em treino">
                <div class="board__top">
                    // o texto troca dentro da mesma região viva; recriar o span reinicia só a animação de entrada
                    <p role="status" class="board__status">
                        {move || {
                            status_key.track();
                            view! { <span class="board__status-text">{move || status.get()}</span> }
                        }}
                    </p>
                    <div class="board__streak">
                        <p class="board__streak-count">
                            <span class="board__streak-num" data-testid="streak">{move || streak.get()}</span>
                            <span class="board__streak-label">"seguidos"</span>
                        </p>
                        <div
                            class="streakbar"
                            role="progressbar"
                            aria-label=format!("Rumo aos {GOAL} seguidos")
                            aria-valuemin="0"
                            aria-valuemax=GOAL.to_string()
                            aria-valuenow=move || streak.get().min(GOAL).to_string()
                        >
                            {(0..GOAL)
                                .map(|i| {
                                    view! {
                                        <span class=move || {
                                            if i < streak.get() { "streakbar__seg streakbar__seg--on" } else { "streakbar__seg" }
                                        }></span>
                                    }
                                })
                                .collect_view()}
                        </div>
                        {move || {
                            let a = attempts.get();
                            let h = hits.get();
                            let bs = both_sides.get();
                            (a > 0 || bs).then(|| {
                                let pct = (h * 100).checked_div(a).unwrap_or(0);
                                view! {
                                    <p class="board__stats">
                                        {bs.then(|| format!("P1: {}/{SIDE_GOAL} · P2: {}/{SIDE_GOAL}", hits_right.get().min(SIDE_GOAL), hits_left.get().min(SIDE_GOAL)))}
                                        {(bs && a > 0).then_some(" · ")}
                                        {(a > 0).then(|| format!("{h}/{a} ({pct}%)"))}
                                    </p>
                                }
                            })
                        }}
                    </div>
                </div>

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
                                let st = move || verdict.with(|v| v.steps.get(i).map(|x| x.status).unwrap_or(StepStatus::Pending));
                                let reason = move || verdict.with(|v| v.steps.get(i).and_then(|x| x.reason.clone()));
                                view! {
                                    <li
                                        class=move || format!("step step--{}", st().id())
                                        class:step--current=move || current_step.get() == Some(i)
                                        aria-current=move || (current_step.get() == Some(i)).then_some("step")
                                        data-status=move || st().id()
                                    >
                                        <InputString input=step.label.clone() />
                                        <div class="step__meta">
                                            {move || {
                                                let t = status_text(st());
                                                (!t.is_empty()).then(|| view! { <span class="step__status">{t}</span> })
                                            }}
                                            {move || {
                                                let gap = verdict.with(|v| v.steps.get(i).and_then(|x| x.gap))?;
                                                let before = reference.with(|r| r.get(i).copied().flatten());
                                                Some(view! {
                                                    <span class="step__time" title="Frames desde o golpe anterior">
                                                        {format!("{}f", frames(gap))}
                                                        {before.map(|b| view! { <span class="step__ref">{format!(" · no acerto {}f", frames(b))}</span> })}
                                                    </span>
                                                })
                                            }}
                                        </div>
                                        {move || reason().map(|r| view! { <span class="step__reason">{r}</span> })}
                                    </li>
                                }
                            })
                            .collect_view()
                    }}
                </ol>

                <Show when=move || {
                    if both_sides.get() {
                        hits_right.get() >= SIDE_GOAL && hits_left.get() >= SIDE_GOAL
                    } else {
                        streak.get() >= GOAL
                    }
                }>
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
                            // o degrau seguinte da escada do lutador, se houver
                            let next = ladder_neighbors(&character(&character_id.get()).combos, &id).1.map(|c| c.id.clone());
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
                    <button
                        type="button"
                        class="btn btn--secondary"
                        aria-pressed=move || (!facing_right.get()).to_string()
                        on:click=move |_| flip_side()
                    >
                        {move || side_key().map(|k| view! { <kbd class="btn__key">{k}</kbd> })}
                        "Estou do lado direito"
                    </button>
                    <button
                        type="button"
                        class="btn btn--secondary"
                        aria-pressed=move || paused.get().to_string()
                        on:click=move |_| toggle_pause()
                    >
                        {move || pause_key().map(|k| view! { <kbd class="btn__key">{k}</kbd> })}
                        "Pausar leitura"
                    </button>
                    <button
                        type="button"
                        class="btn btn--secondary"
                        aria-pressed=move || both_sides.get().to_string()
                        on:click=move |_| both_sides.update(|b| *b = !*b)
                    >
                        {format!("{SIDE_GOAL} de cada lado")}
                    </button>
                    <button
                        type="button"
                        class="btn btn--secondary"
                        aria-pressed=move || sound_on.get().to_string()
                        on:click=move |_| sound_on.update(|on| *on = !*on)
                    >
                        "Som"
                    </button>
                    <CompactButton />
                    <button type="button" class="link" on:click=move |_| restart()>"Zerar"</button>
                </div>
            </section>

            <div class="reading">
                <LiveInput held=held socd=socd />
                <InputLog entries=entries />
            </div>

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
                <button type="button" class="link" on:click=restore_defaults>"Restaurar o padrão"</button>
            </details>
        </div>
    }
}
