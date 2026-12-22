use leptos::prelude::*;
use sf6_core::input::device::Device;
use sf6_core::input::layout::Layout;
use sf6_core::progress::{ControlMode, NotationMode};

use crate::state::use_app;

fn plate(metal: bool) -> &'static str {
    if metal { "segmented segmented--metal" } else { "segmented" }
}

/// Setas, números ou os botões de um aparelho: como os comandos aparecem no app inteiro.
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
        <div class=format!("{} segmented--three", plate(metal))>
            {option(NotationMode::Arrows, "Setas")} {option(NotationMode::Numpad, "Números")}
            {option(NotationMode::Buttons, "Botões")}
        </div>
        {move || (s.progress.with(|p| p.notation) == NotationMode::Buttons).then(|| view! { <DeviceSwitch metal=metal /> })}
    }
}

/// De que aparelho são os botões, no modo Botões.
#[component]
fn DeviceSwitch(metal: bool) -> impl IntoView {
    let s = use_app();
    let device = move || s.progress.with(|p| p.device.unwrap_or_default());
    let option = |d: Device| {
        view! {
            <button
                type="button"
                aria-label=d.label()
                title=d.label()
                aria-pressed=move || (device() == d).to_string()
                on:click=move |_| s.set_device(d)
            >
                {if d == Device::Playstation { "PS" } else { d.label() }}
            </button>
        }
    };
    let letters = move || {
        !metal
            && device() == Device::Keyboard
            && s.layout() == Layout::Strive
            && s.control_mode() == ControlMode::Modern
    };
    view! {
        <div class=format!("{} segmented--three", plate(metal)) role="group" aria-label="Aparelho">
            {Device::ALL.map(option)}
        </div>
        {move || letters().then(|| view! {
            <p class="notation__note">"No teclado o NEXUS segue nas letras: o jogo não publicou as teclas dele."</p>
        })}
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
