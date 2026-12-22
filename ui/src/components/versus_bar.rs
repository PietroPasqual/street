use leptos::prelude::*;

use crate::components::icon::Tick;
use crate::components::rolling_number::RollingNumber;

/// Acertos seguidos para o combo contar como dominado.
pub const GOAL: u32 = 10;
/// Acertos de cada lado da tela, no modo "5 de cada lado".
pub const SIDE_GOAL: u32 = GOAL / 2;

/// Duas barras que se encontram num emblema, como as de vida de um jogo de luta. Na sequência, os gomos acendem
/// das pontas para o meio; em "5 de cada lado", cada metade conta os acertos daquele lado da tela.
#[component]
pub fn VersusBar(
    #[prop(into)] streak: Signal<u32>,
    #[prop(into)] p1: Signal<u32>,
    #[prop(into)] p2: Signal<u32>,
    #[prop(into)] both_sides: Signal<bool>,
    #[prop(into)] won: Signal<bool>,
) -> impl IntoView {
    let p1 = Memo::new(move |_| p1.get().min(SIDE_GOAL));
    let p2 = Memo::new(move |_| p2.get().min(SIDE_GOAL));
    let lit = move |i: u32| {
        let left = i < SIDE_GOAL;
        let depth = if left { i } else { GOAL - 1 - i };
        if both_sides.get() {
            depth < if left { p1.get() } else { p2.get() }
        } else {
            streak.get() > depth * 2 + u32::from(!left)
        }
    };
    let half = move |range: std::ops::Range<u32>| {
        range
            .map(|i| view! { <span class="streakbar__seg" class:streakbar__seg--on=move || lit(i)></span> })
            .collect_view()
    };
    let side = move |label: &'static str, class: &'static str, value: Memo<u32>| {
        move || {
            both_sides.get().then(|| {
                view! {
                    <p class=format!("versus__side {class}")>
                        <span>{label}</span>
                        <RollingNumber value=value />
                    </p>
                }
            })
        }
    };
    view! {
        <div class="versus" class:versus--won=move || won.get()>
            {side("P1", "versus__side--p1", p1)}
            <div
                class="streakbar"
                role="progressbar"
                aria-label=move || {
                    if both_sides.get() { format!("Rumo a {SIDE_GOAL} de cada lado") } else { format!("Rumo aos {GOAL} seguidos") }
                }
                aria-valuemin="0"
                aria-valuemax=GOAL.to_string()
                aria-valuenow=move || {
                    if both_sides.get() { p1.get() + p2.get() } else { streak.get().min(GOAL) }.to_string()
                }
                aria-valuetext=move || {
                    both_sides.get().then(|| format!("P1: {} de {SIDE_GOAL}. P2: {} de {SIDE_GOAL}.", p1.get(), p2.get()))
                }
            >
                {half(0..SIDE_GOAL)}
                <span class="versus__emblem" aria-hidden="true">
                    {move || {
                        won.get().then(|| view! {
                            <Tick />
                            <span class="versus__won">"Dominado"</span>
                        })
                    }}
                </span>
                {half(SIDE_GOAL..GOAL)}
            </div>
            {side("P2", "versus__side--p2", p2)}
        </div>
    }
}
