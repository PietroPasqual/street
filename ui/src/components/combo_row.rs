use std::time::Duration;

use leptos::prelude::*;
use sf6_core::data::{Character, Combo, difficulty_label, resource_label, situation_label};
use sf6_core::notation::to_arrows_with;
use sf6_core::progress::{ControlMode, NotationMode};
use wasm_bindgen::JsCast;

use crate::components::art::Face;
use crate::components::input_string::InputString;
use crate::state::{PageId, use_app};

fn write_clipboard(text: &str) -> bool {
    let Some(win) = web_sys::window() else { return false };
    let nav = win.navigator();
    let Ok(clip) = js_sys::Reflect::get(&nav, &"clipboard".into()) else { return false };
    let Ok(write) = js_sys::Reflect::get(&clip, &"writeText".into()) else { return false };
    let Ok(func) = write.dyn_into::<js_sys::Function>() else { return false };
    func.call1(&clip, &text.into()).is_ok()
}

#[component]
pub fn ComboRow(combo: &'static Combo, #[prop(default = None)] character: Option<&'static Character>) -> impl IntoView {
    let s = use_app();
    let done = move || s.is_learned(&combo.id);
    let copied = RwSignal::new(false);
    let game = s.current_game();
    let is_modern = move || game.has_modern && s.control_mode() == ControlMode::Modern;
    let copy = move |_| {
        let modern = is_modern();
        let mode = if modern { ControlMode::Modern } else { ControlMode::Classic };
        let notation = if modern { game.modern_notation } else { game.notation };
        let raw = combo.input_for(mode);
        let text = match s.progress.with_untracked(|p| p.notation) {
            NotationMode::Arrows => to_arrows_with(raw, notation),
            NotationMode::Numpad => raw.to_string(),
        };
        if write_clipboard(&text) {
            copied.set(true);
            set_timeout(move || copied.set(false), Duration::from_millis(1500));
        }
    };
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
                        class="btn btn--secondary btn--small"
                        on:click=copy
                    >
                        {move || if copied.get() { "Copiado!" } else { "Copiar" }}
                    </button>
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
