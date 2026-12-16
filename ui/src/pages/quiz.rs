use leptos::prelude::*;
use sf6_core::quiz::QUESTIONS;

use crate::state::{PageId, use_app};

/// Quiz de nível (provisório: só a primeira pergunta e o "Pular").
#[component]
pub fn Quiz() -> impl IntoView {
    let s = use_app();
    view! {
        <div class="page quiz">
            <h1>{QUESTIONS[0].text}</h1>
            <button class="link" on:click=move |_| s.go(PageId::Inicio, None)>
                "Pular"
            </button>
        </div>
    }
}
