use std::time::Duration;

use leptos::prelude::*;
use sf6_core::data::{Character, Combo, difficulty_label, resource_label, situation_label};
use sf6_core::notation::to_arrows_with;
use sf6_core::progress::{ControlMode, NotationMode};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{JsFuture, spawn_local};

use crate::components::art::Face;
use crate::components::input_string::InputString;
use crate::state::{PageId, use_app};

fn write_clipboard_promise(text: &str) -> Option<js_sys::Promise> {
    let win = web_sys::window()?;
    let nav = win.navigator();
    let clip = js_sys::Reflect::get(&nav, &"clipboard".into()).ok()?;
    let write = js_sys::Reflect::get(&clip, &"writeText".into()).ok()?;
    let func = write.dyn_into::<js_sys::Function>().ok()?;
    let res = func.call1(&clip, &text.into()).ok()?;
    res.dyn_into::<js_sys::Promise>().ok()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CopyState {
    Idle,
    Copied,
    Error,
}

#[component]
pub fn ComboRow(combo: &'static Combo, #[prop(default = None)] character: Option<&'static Character>) -> impl IntoView {
    let s = use_app();
    let done = move || s.is_learned(&combo.id);
    let copy_state = RwSignal::new(CopyState::Idle);
    let copy_seq = StoredValue::new(0u32);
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
        let seq = copy_seq.get_value().wrapping_add(1);
        copy_seq.set_value(seq);
        let Some(promise) = write_clipboard_promise(&text) else {
            copy_state.set(CopyState::Error);
            set_timeout(
                move || {
                    if copy_seq.get_value() == seq {
                        copy_state.set(CopyState::Idle);
                    }
                },
                Duration::from_millis(2000),
            );
            return;
        };
        spawn_local(async move {
            let ok = JsFuture::from(promise).await.is_ok();
            if copy_seq.get_value() != seq {
                return;
            }
            copy_state.set(if ok { CopyState::Copied } else { CopyState::Error });
            set_timeout(
                move || {
                    if copy_seq.get_value() == seq {
                        copy_state.set(CopyState::Idle);
                    }
                },
                Duration::from_millis(1500),
            );
        });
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
                        {move || match copy_state.get() {
                            CopyState::Idle => "Copiar",
                            CopyState::Copied => "Copiado!",
                            CopyState::Error => "Falhou",
                        }}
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
                view! {
                    <div class="ribbon">
                        <div class="ribbon__scroll">
                            <InputString input=combo.input_for(mode).to_string() modern=modern />
                        </div>
                    </div>
                }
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
