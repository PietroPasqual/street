use leptos::prelude::*;
use sf6_core::data::{Character, Combo, difficulty_label, resource_label, situation_label};
use sf6_core::progress::ControlMode;

use crate::components::art::Face;
use crate::components::input_string::InputString;
use crate::state::{PageId, use_app};

#[component]
pub fn ComboRow(combo: &'static Combo, #[prop(default = None)] character: Option<&'static Character>) -> impl IntoView {
    let s = use_app();
    let done = move || s.is_learned(&combo.id);
    let game = s.current_game();
    let is_modern = move || game.has_modern && s.control_mode() == ControlMode::Modern;
    view! {
        <li class=move || if done() { "combo combo--done" } else { "combo" } data-anchor=combo.id.clone()>
            <div class="combo__head">
                <h3 class="combo__name">
                    {character.map(|c| {
                        view! {
                            <span class="combo__char">
                                <Face id=c.id.clone() class="combo__face" />
                                {c.name.clone()}
                            </span>
                        }
                    })}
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
            {move || {
                let modern = is_modern();
                let mode = if modern { ControlMode::Modern } else { ControlMode::Classic };
                view! { <InputString input=combo.input_for(mode).to_string() modern=modern /> }
            }}
            <p class="combo__meta">
                <span class=format!("diff diff--{}", combo.difficulty)>{difficulty_label(combo.difficulty)}</span>
                {move || (is_modern() && combo.modern_input.is_some()).then(|| view! { <span class="combo__mode">{game.modern_label}</span> })}
                {combo.situation.map(|x| view! { <span class="combo__situation">{situation_label(x)}</span> })}
                <span>{resource_label(combo.resource)}</span>
                {combo.damage.map(|d| view! { <span>{format!("{d} de dano")}</span> })}
                {(combo.position.as_deref() == Some("canto")).then(|| view! { <span>"Só no canto"</span> })}
                {combo.review.unwrap_or(false).then(|| view! { <span class="review">"Revisar no Training Mode"</span> })}
            </p>
            {combo.when.clone().map(|w| view! { <p class="combo__when"><strong>"Quando usar: "</strong>{w}</p> })}
            <p class="combo__tip">{combo.tip.clone()}</p>
        </li>
    }
}
