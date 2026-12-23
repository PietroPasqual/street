use leptos::prelude::*;
use sf6_core::data::Character;
use sf6_core::progress::MAX_FAVORITES;

use crate::components::icon::{Icon, IconName};
use crate::state::use_app;

/// Estrela de "main": marca até três lutadores que sobem para o topo do elenco, do Treino e do Início.
/// `compact` é a estrela solta do cartão do elenco; sem ele, o botão com texto da página do lutador.
#[component]
pub fn MainButton(character: &'static Character, #[prop(optional)] compact: bool) -> impl IntoView {
    let s = use_app();
    let on = Memo::new(move |_| s.is_main(&character.id));
    // com três mains, a estrela dos outros avisa em vez de sumir (desligar o botão esconderia o porquê)
    let blocked = move || !on.get() && s.mains_full();
    let title = move || {
        if blocked() {
            format!("Já há {MAX_FAVORITES} mains. Desmarque um para trocar.")
        } else if on.get() {
            "Tirar dos mains".to_owned()
        } else {
            "Marcar como main".to_owned()
        }
    };
    view! {
        <button
            type="button"
            class=if compact { "star" } else { "btn btn--secondary btn--small star-btn" }
            aria-label=compact.then(|| format!("Main: {}", character.name))
            aria-pressed=move || on.get().to_string()
            aria-disabled=move || blocked().then_some("true")
            data-tip=title
            on:click=move |_| {
                if !blocked() {
                    s.toggle_main(&character.id);
                }
            }
        >
            <Icon name=IconName::Star />
            {(!compact).then_some("Main")}
        </button>
    }
}
