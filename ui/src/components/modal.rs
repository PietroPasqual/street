use leptos::ev;
use leptos::html::Dialog;
use leptos::prelude::*;

use crate::state::use_app;

/// A moldura de toda janela de diálogo. Ela abre com `show()`, e não com `showModal()`, que travaria também a barra
/// da janela: quem fica parado atrás dela é só o app (o `inert` da `.shell`).
#[component]
pub fn Modal(
    class: &'static str,
    #[prop(into)] title: String,
    /// Sem o cabeçalho com o título e o "Fechar", para a busca, que já começa pelo campo.
    #[prop(optional)]
    bare: bool,
    children: Children,
) -> impl IntoView {
    let s = use_app();
    let dialog = NodeRef::<Dialog>::new();
    Effect::new(move |_| {
        if let Some(d) = dialog.get() {
            d.show();
        }
    });
    let keys = window_event_listener(ev::keydown, move |e| {
        if e.key() == "Escape" && !e.default_prevented() {
            e.prevent_default();
            s.close_overlay();
        }
    });
    on_cleanup(move || keys.remove());
    let head = (!bare).then(|| {
        view! {
            <header class="modal__head">
                <h2>{title.clone()}</h2>
                <button type="button" class="btn btn--secondary btn--small" on:click=move |_| s.close_overlay()>
                    "Fechar"
                </button>
            </header>
        }
    });
    view! {
        <div class="veil" on:click=move |_| s.close_overlay()></div>
        <dialog class=format!("modal {class}") node_ref=dialog aria-modal="true" aria-label=title>
            {head}
            {children()}
        </dialog>
    }
}
