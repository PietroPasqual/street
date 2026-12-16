use leptos::prelude::*;
use sf6_core::data::{Combo, difficulty_label, resource_label};

use crate::components::input_string::InputString;
use crate::state::{PageId, use_app};

#[component]
pub fn ComboRow(combo: &'static Combo, #[prop(optional)] character_name: Option<&'static str>) -> impl IntoView {
    let s = use_app();
    let done = move || s.is_learned(&combo.id);
    view! {
        <li class=move || if done() { "combo combo--done" } else { "combo" }>
            <div class="combo__head">
                <h3 class="combo__name">
                    {character_name.map(|n| view! { <span class="combo__char">{n}</span> })}
                    {combo.name.clone()}
                </h3>
                <div class="combo__actions">
                    <button
                        type="button"
                        class="btn btn--go btn--small"
                        on:click=move |_| s.go(PageId::Treino, Some(combo.id.clone()))
                    >
                        "Treinar"
                    </button>
                    <button
                        type="button"
                        class="btn btn--learn btn--small"
                        aria-pressed=move || done().to_string()
                        on:click=move |_| s.toggle(&combo.id)
                    >
                        {move || if done() { "Aprendido" } else { "Marcar como aprendido" }}
                    </button>
                </div>
            </div>
            <InputString input=combo.input.clone() />
            <p class="combo__meta">
                <span class=format!("diff diff--{}", combo.difficulty)>{difficulty_label(combo.difficulty)}</span>
                <span>{resource_label(combo.resource)}</span>
                {combo.damage.map(|d| view! { <span>{format!("{d} de dano")}</span> })}
                {(combo.position.as_deref() == Some("canto")).then(|| view! { <span>"Só no canto"</span> })}
                {combo.review.unwrap_or(false).then(|| view! { <span class="review">"Revisar no Training Mode"</span> })}
            </p>
            <p class="combo__tip">{combo.tip.clone()}</p>
        </li>
    }
}
