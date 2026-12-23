use leptos::prelude::*;
use sf6_core::input::combo::Step;
use sf6_core::rhythm::{Beat, Source};

use crate::components::icon::{Icon, IconName};

/// De onde vêm as marcas, numa frase.
fn origin(beats: &[Beat]) -> String {
    let has = |source| beats.iter().skip(1).any(|b| b.source == source);
    let mut from = Vec::new();
    if has(Source::Confirmed) {
        from.push("do acerto que você confirmou");
    }
    if has(Source::Game) {
        from.push("dos dados do jogo");
    }
    if has(Source::Habit) {
        from.push("do seu costume");
    }
    let rough = if has(Source::Rough) { " As marcas tracejadas são aproximadas." } else { "" };
    format!("Tempos {}.{rough}", from.join(" e "))
}

/// Uma marca na linha do tempo: o passo (do zero) e o frame em que ele cai.
type Mark = (usize, u32);

fn running(gaps: impl Iterator<Item = Mark>) -> Vec<Mark> {
    gaps.scan(0, |at, (step, gap)| {
        *at += gap;
        Some((step, *at))
    })
    .collect()
}

/// O ritmo do combo numa linha do tempo, com os golpes da pessoa logo embaixo.
#[component]
pub fn RhythmStrip(
    #[prop(into)] steps: Signal<Vec<Step>>,
    #[prop(into)] beats: Signal<Vec<Beat>>,
    /// Os golpes certos da tentativa: o passo e os frames desde o anterior.
    #[prop(into)]
    played: Signal<Vec<Mark>>,
    /// Quantos passos do combo ficaram antes do primeiro daqui.
    #[prop(into)]
    offset: Signal<usize>,
    /// O passo que está soando.
    #[prop(into)]
    lit: Signal<Option<usize>>,
    slow: RwSignal<bool>,
    #[prop(into)] key: Signal<Option<String>>,
    #[prop(into)] on_play: Callback<()>,
) -> impl IntoView {
    let lesson = Memo::new(move |_| beats.with(|b| running(b.iter().map(|b| (b.step, b.frames)))));
    let mine = Memo::new(move |_| running(played.get().into_iter()));
    let length = Memo::new(move |_| {
        let end = |m: &Vec<Mark>| m.last().map_or(0, |m| m.1);
        lesson.with(end).max(mine.with(end)).max(1)
    });
    let left = move |at: u32| format!("--at: {:.2}%;", f64::from(at) * 100.0 / f64::from(length.get()));
    let name = move |i: usize| steps.with(|s| s.get(i).map(|s| s.label.clone()).unwrap_or_default());
    view! {
        <section class="rhythm" aria-label="Ritmo do combo">
            <div class="rhythm__lanes">
                <span class="rhythm__who" id="ritmo-certo">"Ritmo"</span>
                <ol class="rhythm__lane" aria-labelledby="ritmo-certo">
                    {move || {
                        let at = lesson.get();
                        beats
                            .get()
                            .into_iter()
                            .zip(at)
                            .map(|(beat, (i, at))| {
                                let rough = beat.source == Source::Rough;
                                let about = if rough { "cerca de " } else { "" };
                                let label = if beat.frames == 0 {
                                    format!("{}, abre", name(i))
                                } else {
                                    format!("{}, {about}{} frames depois", name(i), beat.frames)
                                };
                                let spoken = label.clone();
                                view! {
                                    <li
                                        class="rhythm__mark"
                                        class:rhythm__mark--rough=rough
                                        class:rhythm__mark--lit=move || lit.get() == Some(i)
                                        style=move || left(at)
                                        data-tip=label
                                    >
                                        <span aria-hidden="true">{i + 1 + offset.get()}</span>
                                        <span class="sr">{spoken}</span>
                                    </li>
                                }
                            })
                            .collect_view()
                    }}
                </ol>
                <span class="rhythm__who" id="ritmo-seu">"Você"</span>
                <ol class="rhythm__lane rhythm__lane--mine" aria-labelledby="ritmo-seu">
                    {move || {
                        mine.get()
                            .into_iter()
                            .map(|(i, at)| {
                                view! {
                                    <li class="rhythm__mark rhythm__mark--mine" style=move || left(at)>
                                        <span class="sr">{format!("{}, aos {at} frames", name(i))}</span>
                                    </li>
                                }
                            })
                            .collect_view()
                    }}
                </ol>
            </div>
            <div class="rhythm__foot">
                <button type="button" class="btn btn--secondary btn--small" on:click=move |_| on_play.run(())>
                    {move || key.get().map(|k| view! { <kbd class="btn__key">{k}</kbd> })}
                    <Icon name=IconName::Rhythm />
                    "Ouvir o ritmo"
                </button>
                <button
                    type="button"
                    class="btn btn--secondary btn--small"
                    aria-pressed=move || slow.get().to_string()
                    data-tip="Toca na metade da velocidade"
                    on:click=move |_| slow.update(|s| *s = !*s)
                >
                    "Mais devagar"
                </button>
                <p class="rhythm__note">{move || beats.with(|b| origin(b))}</p>
            </div>
        </section>
    }
}
