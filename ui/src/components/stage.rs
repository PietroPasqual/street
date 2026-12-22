use leptos::prelude::*;
use sf6_core::data::{Character, difficulty_label};
use sf6_core::progress::ControlMode;

use crate::components::art::Portrait;
use crate::components::main_button::MainButton;
use crate::components::switches::{ControlSwitch, NotationSwitch};
use crate::state::use_app;

/// Palco do lutador: nome, resumo, quanto da escada já foi e os controles que mudam os combos da página,
/// com o retrato num plano diagonal e o nome gigante atrás dele.
#[component]
pub fn Stage(character: &'static Character, #[prop(into)] on_notes: Callback<()>) -> impl IntoView {
    let s = use_app();
    let c = character;
    let game = s.current_game();
    let total = c.combos.len();
    let controls = move || if s.control_mode() == ControlMode::Modern { game.modern_label } else { "Clássico" };
    view! {
        <header class="detail__header detail__banner">
            <div class="stage__plane" aria-hidden="true"></div>
            <span class="stage__mark" aria-hidden="true" style=format!("--len: {};", c.name.chars().count())>
                {c.name.clone()}
            </span>
            <Portrait id=c.id.clone() class="detail__portrait" />
            <div class="stage__glass" aria-hidden="true"></div>
            <div class="stage__copy">
                <p class="stage__pill">
                    <span>{game.short}</span>
                    {game.has_modern.then(|| view! { <span>{controls}</span> })}
                    {(total > 0).then(|| view! { <span>{format!("{total} combos")}</span> })}
                </p>
                <h1 class="detail__name">{c.name.clone()}</h1>
                <p class="detail__facts">
                    <span>{c.archetype.clone()}</span>
                    <span class=format!("diff diff--{}", c.difficulty)>{difficulty_label(c.difficulty)}</span>
                    <span>{c.release.clone()}</span>
                    <span>{format!("Ref.: {}", c.patch)}</span>
                    <MainButton character=c />
                </p>
                <p class="detail__summary">{c.summary.clone()}</p>
                {c.review.unwrap_or(false).then(|| view! {
                    <p class="review review--block">"Parte deste conteúdo ainda não foi conferida. Revise no Training Mode."</p>
                })}
                {(total > 0).then(|| view! { <Mastery character=c /> })}
                <div class="stage__controls">
                    <div role="group" aria-label="Escrita dos golpes">
                        <NotationSwitch metal=true />
                    </div>
                    {game.has_modern.then(|| view! {
                        <div role="group" aria-label="Controle dos combos">
                            <ControlSwitch metal=true />
                        </div>
                    })}
                    <button type="button" class="btn btn--secondary btn--small" on:click=move |_| on_notes.run(())>
                        "Notas pessoais"
                    </button>
                </div>
            </div>
        </header>
    }
}

/// Um gomo por combo do lutador, aceso conforme são aprendidos.
#[component]
fn Mastery(character: &'static Character) -> impl IntoView {
    let s = use_app();
    let total = character.combos.len();
    let learned = Memo::new(move |_| character.combos.iter().filter(|x| s.is_learned(&x.id)).count());
    let segments = (0..total)
        .map(|i| view! { <span class="mastery__seg" class:mastery__seg--on=move || i < learned.get()></span> })
        .collect_view();
    view! {
        <div class="mastery">
            <p class="mastery__head">
                <span>"Domínio"</span>
                <span class="mastery__count">{move || format!("{}/{total}", learned.get())}</span>
            </p>
            <div
                class="mastery__bar"
                role="progressbar"
                aria-label=format!("Domínio de {}", character.name)
                aria-valuemin="0"
                aria-valuemax=total.to_string()
                aria-valuenow=move || learned.get().to_string()
            >
                {segments}
            </div>
        </div>
    }
}
