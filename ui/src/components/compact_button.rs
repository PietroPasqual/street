use leptos::prelude::*;
use wasm_bindgen::JsValue;

use crate::bridge;

fn set_root_compact(on: bool) {
    if let Some(root) = document().document_element() {
        let _ = root.class_list().toggle_with_force("compact", on);
    }
    bridge::fire("set_compact", bridge::args(&[("on", JsValue::from_bool(on))]));
}

/// Botão "Janela compacta": deixa o app pequeno e por cima do jogo. Só aparece no app desktop;
/// ao sair da tela, a janela volta ao tamanho normal.
#[component]
pub fn CompactButton() -> impl IntoView {
    let compact = RwSignal::new(false);
    Effect::new(move |_| set_root_compact(compact.get()));
    on_cleanup(move || set_root_compact(false));
    bridge::available().then(|| {
        view! {
            <button
                type="button"
                class="btn btn--secondary"
                aria-pressed=move || compact.get().to_string()
                on:click=move |_| compact.update(|c| *c = !*c)
            >
                "Janela compacta"
            </button>
        }
    })
}
