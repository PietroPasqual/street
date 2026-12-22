//! O que fica embaixo do quadro: a conta da sessão, o histórico do combo e de onde vêm os comandos.
use leptos::prelude::*;
use sf6_core::history::Practice;
use sf6_core::hud::Mode;
use sf6_core::input::combo::Step;
use sf6_core::session::Session;

use crate::components::practice_history::PracticeHistory;
use crate::components::step_accuracy_chart::{Drill, StepAccuracyChart};
use crate::input::Inputs;

#[component]
pub fn SessionPanel(
    session: Memo<Session>,
    /// Os passos que o quadro pede agora: o combo ou um trecho dele.
    steps: Memo<Vec<Step>>,
    full_steps: Memo<Vec<Step>>,
    mode: Memo<Mode>,
    offset: Memo<usize>,
    #[prop(into)] drill: Signal<Option<Drill>>,
    practice: Memo<Practice>,
    /// A confirmação tem a própria conta, no quadro.
    #[prop(into)]
    show_session: Signal<bool>,
    #[prop(into)] show_history: Signal<bool>,
    #[prop(into)] confirm_key: Signal<Option<String>>,
    #[prop(into)] on_forget: Callback<()>,
) -> impl IntoView {
    view! {
        <Show when=move || show_session.get()>
            <StepAccuracyChart session=session steps=steps mode=mode offset=offset drill=drill />
        </Show>
        <Show when=move || show_history.get()>
            <PracticeHistory practice=practice steps=full_steps key=confirm_key on_forget=on_forget />
        </Show>
    }
}

/// Se o teclado e o controle estão sendo lidos, e com o jogo em foco ou não.
#[component]
pub fn Sources(inputs: Inputs) -> impl IntoView {
    view! {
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
    }
}
