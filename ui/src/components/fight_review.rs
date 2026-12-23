//! Depois da luta: o que mais quebrou, momento a momento, e o diário das lutas.
use leptos::html::Section;
use leptos::prelude::*;
use sf6_core::data::{Character, Combo};
use sf6_core::diary::{FightNote, FightResult, TAGS, tag_text};
use sf6_core::history::date_label;
use sf6_core::hud::Mode;
use sf6_core::input::layout::Layout;
use sf6_core::input::log::{direction_trail, frames};
use sf6_core::input::types::Entry;
use sf6_core::piece::around;
use sf6_core::review::{DrillTarget, FightMoment, summarize_fight};
use sf6_core::session::Side;

use crate::components::character_options::CharacterOptions;
use crate::components::icon::Tick;
use crate::components::input_log::press_view;
use crate::components::step_accuracy_chart::{Drill, StepAccuracyChart, in_words};
use crate::state::{Recording, today, use_app};

/// "2:05" desde o começo da gravação.
fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// Os apertos do momento, com as direções e os frames entre eles.
fn trail(layout: Layout, executed: &[Entry]) -> impl IntoView + use<> {
    let presses: Vec<usize> =
        executed.iter().enumerate().filter(|(_, e)| !e.press.is_empty()).map(|(i, _)| i).collect();
    presses
        .iter()
        .enumerate()
        .map(|(n, &i)| {
            let gap = n.checked_sub(1).map(|before| frames(executed[i].t - executed[presses[before]].t));
            view! {
                <li class="moment__press">
                    {gap.map(|f| view! { <span class="log__gap">{format!("{f}f")}</span> })}
                    {press_view(layout, &direction_trail(executed, i), &executed[i])}
                </li>
            }
        })
        .collect_view()
}

/// A revisão de uma luta gravada.
#[component]
pub fn FightReview(
    recording: Recording,
    fighter: &'static Character,
    combo: &'static Combo,
    /// Recebe o foco quando a pessoa encerra a gravação.
    section: NodeRef<Section>,
    #[prop(into)] on_drill: Callback<DrillTarget>,
    /// Há um ritmo para ouvir naquele passo?
    #[prop(into)]
    can_listen: Callback<usize, bool>,
    #[prop(into)] on_listen: Callback<usize>,
) -> impl IntoView {
    let s = use_app();
    let layout = s.layout();
    let Recording { log, session, .. } = recording;
    let steps = layout.parse(fighter, &combo.input);
    let summary = summarize_fight(&steps, log.moments());
    let total = log.total();
    let verdict = match &summary.worst {
        Some(worst) => worst.text.clone(),
        None if summary.hits < summary.attempts => {
            "Nenhum erro de execução: você só parou antes de terminar.".to_owned()
        }
        None => "Nenhum combo quebrou.".to_owned(),
    };
    let left_out = (log.dropped() > 0).then(|| {
        let shown = log.moments().len();
        format!("A luta teve {} momentos; aqui estão os últimos {shown}.", total.attempts)
    });
    let mirrored = log.moments().any(|m| m.side == Some(Side::P2));

    let card = |m: &FightMoment| {
        let drill = m.card.drill.map(|to| {
            let piece = around(&steps, to.step).is_some();
            view! {
                <div class="moment__actions">
                    <button type="button" class="btn btn--secondary btn--small" on:click=move |_| on_drill.run(to)>
                        {if piece { "Treinar só este trecho" } else { "Treinar este combo" }}
                    </button>
                    {can_listen
                        .run(to.step)
                        .then(|| {
                            view! {
                                <button type="button" class="link" on:click=move |_| on_listen.run(to.step)>
                                    "Ouvir o ritmo deste passo"
                                </button>
                            }
                        })}
                </div>
            }
        });
        let kind = match (m.success, &m.edge_warning) {
            (false, _) => "bad",
            (true, Some(_)) => "warn",
            (true, None) => "good",
        };
        view! {
            <li class=format!("aside aside--{kind} moment")>
                <p class="moment__when">
                    <span>{clock(m.elapsed_s)}</span>
                    {m.side.map(|side| view! { <span class="moment__side">{side.label()}</span> })}
                </p>
                <div class="moment__body">
                    <h3>{(kind == "good").then(|| view! { <Tick /> })} {m.card.headline.clone()}</h3>
                    <p>{m.card.what_you_did.clone()}</p>
                    <p class="moment__fix">{m.card.how_to_improve.clone()}</p>
                    <ol class="moment__trail" aria-label="O que você apertou">{trail(layout, &m.executed)}</ol>
                    {drill}
                </div>
            </li>
        }
    };
    let cards = log.moments().map(card).collect_view();

    let worst = summary.worst.map(|w| w.step);
    let note = StoredValue::new(FightNote {
        day: today(),
        combo: combo.id.clone(),
        opponent: String::new(),
        result: None,
        tags: Vec::new(),
        attempts: total.attempts,
        hits: total.hits,
        worst,
    });
    let chart_steps = steps.clone();
    let allowed = steps;
    let drill = Drill {
        allowed: Callback::new(move |i| around(&allowed, i).is_some()),
        start: Callback::new(move |step| on_drill.run(DrillTarget { step, side: None })),
    };
    view! {
        <section class="session fight-review" aria-labelledby="revisao-titulo" tabindex="-1" node_ref=section>
            <div class="fight-review__head">
                <h2 id="revisao-titulo">"Revisão da luta"</h2>
                <button type="button" class="link" on:click=move |_| s.review.set(None)>"Fechar revisão"</button>
            </div>
            <p class="fight-review__what">{format!("{}: {}", fighter.name, combo.name)}</p>
            <p class="fight-review__verdict">
                <strong>{format!("{}.", in_words(total))}</strong>
                " "
                {verdict}
            </p>
            <p class="history__line">"O app lê os seus comandos, não a tela: ele não sabe se o golpe acertou o rival."</p>
            <DiaryForm note=note />
            {left_out.map(|text| view! { <p class="history__line">{text}</p> })}
            {mirrored
                .then(|| {
                    view! {
                        <p class="history__line">"No lado P2, os comandos aparecem virados, como o combo é escrito: → é a frente."</p>
                    }
                })}
            <ol class="moments" aria-label="Momentos da luta">{cards}</ol>
            <StepAccuracyChart
                session=Signal::stored(session)
                steps=Signal::stored(chart_steps)
                mode=Mode::Fight
                offset=Signal::stored(0)
                drill=Signal::stored(Some(drill))
            />
        </section>
    }
}

/// Contra quem foi e como acabou: só entra no diário se a pessoa guardar.
#[component]
fn DiaryForm(note: StoredValue<FightNote>) -> impl IntoView {
    let s = use_app();
    let opponent = RwSignal::new(String::new());
    let result = RwSignal::new(None::<FightResult>);
    let tags = RwSignal::new(Vec::<String>::new());
    let saved = RwSignal::new(false);
    let save = move |_| {
        let done = FightNote {
            opponent: opponent.get_untracked(),
            result: result.get_untracked(),
            tags: tags.get_untracked(),
            ..note.get_value()
        };
        s.diary.update(|d| d.add(done));
        saved.set(true);
    };
    let results = FightResult::BOTH
        .map(|r| {
            view! {
                <button
                    type="button"
                    aria-pressed=move || (result.get() == Some(r)).to_string()
                    // apertar de novo tira a escolha
                    on:click=move |_| result.update(|x| *x = if *x == Some(r) { None } else { Some(r) })
                >
                    {r.label()}
                </button>
            }
        })
        .collect_view();
    let chips = TAGS
        .map(|(id, _)| {
            let text = tag_text(s.layout(), id);
            let on = move || tags.with(|t| t.iter().any(|x| x == id));
            view! {
                <button
                    type="button"
                    class="btn btn--secondary btn--small"
                    aria-pressed=move || on().to_string()
                    on:click=move |_| {
                        tags.update(|t| {
                            let before = t.len();
                            t.retain(|x| x != id);
                            if t.len() == before {
                                t.push(id.to_owned());
                            }
                        });
                    }
                >
                    {text}
                </button>
            }
        })
        .collect_view();
    view! {
        <Show
            when=move || !saved.get()
            fallback=|| view! { <p class="fight-review__saved"><Tick /> "Luta guardada no diário."</p> }
        >
            <form class="filters fight-review__form" aria-label="Diário da luta" on:submit=|e| e.prevent_default()>
                <label>
                    <span>"Rival"</span>
                    <select class="fighters" on:change=move |e| opponent.set(event_target_value(&e))>
                        <option value="">"Sem anotar"</option>
                        <CharacterOptions characters=s.content().characters().iter().collect() selected=opponent />
                    </select>
                </label>
                <div class="segmented fight-review__result" role="group" aria-label="Resultado">{results.clone()}</div>
                <div class="fight-review__tags" role="group" aria-label="O que aconteceu">{chips.clone()}</div>
                <button type="button" class="btn btn--primary" on:click=save>"Guardar no diário"</button>
            </form>
        </Show>
    }
}

/// As lutas guardadas, da mais nova para a mais antiga.
#[component]
pub fn FightDiary() -> impl IntoView {
    let s = use_app();
    // a luta que a pessoa pediu para apagar, à espera do segundo clique
    let asking = RwSignal::new(None::<usize>);
    let row = move |i: usize, n: &FightNote| {
        let combo = s.find_combo(&n.combo).map_or_else(
            || "Combo que não existe mais".to_owned(),
            |(fighter, combo)| format!("{}: {}", fighter.name, combo.name),
        );
        let head = [
            Some(date_label(n.day)),
            n.result.map(|r| r.label().to_owned()),
            s.content().get_character(&n.opponent).map(|c| format!("contra {}", c.name)),
        ];
        let tally = sf6_core::session::Tally { attempts: n.attempts, hits: n.hits };
        let worst = n.worst.map(|w| format!(" Quebrou mais no passo {}.", w + 1)).unwrap_or_default();
        let tags: Vec<&str> = n.tags.iter().filter_map(|t| tag_text(s.layout(), t)).collect();
        view! {
            <li class="diary__note">
                <div>
                    <p class="diary__head">{head.into_iter().flatten().collect::<Vec<_>>().join(" · ")}</p>
                    <p>{format!("{combo}. {}.{worst}", in_words(tally))}</p>
                    {(!tags.is_empty()).then(|| view! { <p class="diary__tags">{tags.join(" · ")}</p> })}
                </div>
                <button
                    type="button"
                    class="link"
                    on:click=move |_| {
                        if asking.get_untracked() == Some(i) {
                            asking.set(None);
                            s.diary.update(|d| d.remove(i));
                        } else {
                            asking.set(Some(i));
                        }
                    }
                >
                    {move || if asking.get() == Some(i) { "Apagar mesmo?" } else { "Apagar" }}
                </button>
            </li>
        }
    };
    // as lutas dos outros jogos ficam no Treino deles
    let own = move || {
        s.diary.with(|d| {
            let notes = d.notes().iter().enumerate().rev();
            notes.filter(|(_, n)| !s.is_elsewhere(&n.combo)).map(|(i, n)| (i, n.clone())).collect::<Vec<_>>()
        })
    };
    let rows = move || own().iter().map(|(i, n)| row(*i, n)).collect_view();
    view! {
        <Show when=move || !own().is_empty()>
            <section class="session diary" aria-labelledby="diario-titulo">
                <h2 id="diario-titulo">"Diário das lutas"</h2>
                <ol class="diary__list" aria-label="Lutas guardadas">{rows}</ol>
            </section>
        </Show>
    }
}
