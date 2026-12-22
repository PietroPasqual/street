use leptos::prelude::*;
use sf6_core::progress::{ControlMode, NotationMode};

use crate::state::use_app;

fn plate(metal: bool) -> &'static str {
    if metal { "segmented segmented--metal" } else { "segmented" }
}

/// Setas ou números: como os comandos aparecem no app inteiro.
#[component]
pub fn NotationSwitch(#[prop(optional)] metal: bool) -> impl IntoView {
    let s = use_app();
    let option = move |mode: NotationMode, label: &'static str| {
        view! {
            <button
                type="button"
                aria-pressed=move || (s.progress.with(|p| p.notation) == mode).to_string()
                on:click=move |_| s.set_notation(mode)
            >
                {label}
            </button>
        }
    };
    view! {
        <div class=plate(metal)>
            {option(NotationMode::Arrows, "Setas")} {option(NotationMode::Numpad, "Números")}
        </div>
    }
}

/// Clássico ou o controle simplificado do jogo (Moderno, NEXUS). Só faz sentido nos jogos que têm os dois.
#[component]
pub fn ControlSwitch(#[prop(optional)] metal: bool) -> impl IntoView {
    let s = use_app();
    let option = move |mode: ControlMode, label: &'static str| {
        view! {
            <button
                type="button"
                aria-pressed=move || (s.control_mode() == mode).to_string()
                on:click=move |_| s.set_control_mode(mode)
            >
                {label}
            </button>
        }
    };
    view! {
        <div class=plate(metal)>
            {option(ControlMode::Classic, "Clássico")}
            {option(ControlMode::Modern, s.current_game().modern_label)}
        </div>
    }
}
