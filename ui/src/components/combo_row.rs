use leptos::prelude::*;
use sf6_core::data::{Character, Combo, difficulty_label, resource_label, situation_label};
use sf6_core::moves::{combo_changes, frames, has_frames};
use sf6_core::notation::to_arrows_with;
use sf6_core::progress::{ControlMode, NotationMode};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{JsFuture, spawn_local};

use crate::components::art::Face;
use crate::components::input_string::InputString;
use crate::state::{AppState, PageId, use_app};

fn write_clipboard_promise(text: &str) -> Option<js_sys::Promise> {
    let win = web_sys::window()?;
    let nav = win.navigator();
    let clip = js_sys::Reflect::get(&nav, &"clipboard".into()).ok()?;
    let write = js_sys::Reflect::get(&clip, &"writeText".into()).ok()?;
    let func = write.dyn_into::<js_sys::Function>().ok()?;
    let res = func.call1(&clip, &text.into()).ok()?;
    res.dyn_into::<js_sys::Promise>().ok()
}

/// Copia um texto e avisa.
pub fn copy(s: AppState, text: String, done: &'static str) {
    let failed = move || s.toasts.failed("Não deu para copiar. Selecione o texto na tela e use Ctrl+C.");
    let Some(promise) = write_clipboard_promise(&text) else { return failed() };
    spawn_local(async move {
        if JsFuture::from(promise).await.is_ok() {
            s.toasts.done(done, Some(text));
        } else {
            failed();
        }
    });
}

#[component]
pub fn ComboRow(
    combo: &'static Combo,
    #[prop(default = None)] character: Option<&'static Character>,
    /// Botões a mais, depois dos de sempre.
    #[prop(optional, into)]
    extra: Option<ViewFn>,
) -> impl IntoView {
    let s = use_app();
    let done = move || s.is_learned(&combo.id);
    let game = s.current_game();
    let owner = character.or_else(|| s.find_combo(&combo.id).map(|(fighter, _)| fighter));
    // sem versão nesse controle, o combo continua nos botões do Clássico
    let is_modern = move || combo.is_modern_in(s.control_mode());
    let patched: &'static [String] = if has_frames(game.id) { combo_changes(&combo.id) } else { &[] };
    let on_copy = move |_| {
        let modern = is_modern();
        let mode = if modern { ControlMode::Modern } else { ControlMode::Classic };
        let notation = if modern { game.modern_notation } else { game.notation };
        let raw = combo.input_for(mode);
        let text = match s.progress.with_untracked(|p| p.notation) {
            // o texto copiado vai para outras pessoas: as siglas todo mundo lê, os botões mudam de um para outro
            NotationMode::Arrows | NotationMode::Buttons => to_arrows_with(raw, notation),
            NotationMode::Numpad => raw.to_string(),
        };
        copy(s, text, "Combo copiado");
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
                        on:click=on_copy
                    >
                        "Copiar"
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
                    {extra.map(|extra| extra.run())}
                </div>
            </div>
            {move || {
                let modern = is_modern();
                let mode = if modern { ControlMode::Modern } else { ControlMode::Classic };
                view! {
                    <div class="ribbon">
                        <div class="ribbon__scroll">
                            <InputString input=combo.input_for(mode).to_string() modern=modern fighter=owner />
                        </div>
                    </div>
                }
            }}
            <p class="combo__meta">
                <span class=format!("diff diff--{}", combo.difficulty)>{difficulty_label(combo.difficulty)}</span>
                {move || is_modern().then(|| view! { <span class="combo__mode">{game.modern_label}</span> })}
                {combo.situation.map(|x| view! { <span class="combo__situation">{situation_label(x)}</span> })}
                <span>{resource_label(combo.resource)}</span>
                {move || {
                    combo.damage_for(s.control_mode()).map(|d| view! { <span>{format!("{d} de dano")}</span> })
                }}
                {(combo.position.as_deref() == Some("canto")).then(|| view! { <span>"Só no canto"</span> })}
                {combo.review.unwrap_or(false).then(|| view! { <span class="review">"Revisar no Training Mode"</span> })}
            </p>
            {move || {
                (s.control_mode() == ControlMode::Modern)
                    .then(|| combo.modern_gap(game.modern_label))
                    .flatten()
                    .map(|gap| view! { <p class="combo__gap">{gap}</p> })
            }}
            {(!patched.is_empty()).then(|| view! {
                <p class="aside aside--bare combo__patch">
                    <strong>{format!("Mudou no patch {}: ", frames().patch)}</strong>
                    {patched.join(" · ")}
                </p>
            })}
            {combo.when.clone().map(|w| view! { <p class="combo__when"><strong>"Quando usar: "</strong>{w}</p> })}
            {(!combo.tip.is_empty()).then(|| view! { <p class="combo__tip">{combo.tip.clone()}</p> })}
        </li>
    }
}
