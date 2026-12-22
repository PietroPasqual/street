use std::time::Duration;

use leptos::html::Textarea;
use leptos::prelude::*;
use sf6_core::data::Character;

use crate::state::{Drawer, use_app};

/// Espera depois da última tecla antes de gravar.
const SAVE_DELAY: Duration = Duration::from_millis(400);

/// Abre e fecha a gaveta. Ela abre pela legenda: o campo de notas fica a um clique, para os golpes do Treino
/// não caírem nele.
#[component]
pub fn NotesButton() -> impl IntoView {
    let s = use_app();
    let open = move || s.drawer.with(Option::is_some);
    view! {
        <button
            type="button"
            class="btn btn--secondary board__notes"
            aria-expanded=move || open().to_string()
            on:click=move |_| s.drawer.set((!untrack(open)).then(Drawer::default))
        >
            "Notas e legenda"
        </button>
    }
}

/// Campo de notas de um lutador. Grava sozinho: um instante depois de parar de digitar, ao sair do campo e ao fechar.
#[component]
pub fn NotesEditor(character: &'static Character, field: NodeRef<Textarea>) -> impl IntoView {
    let s = use_app();
    let draft = RwSignal::new(s.note_for(&character.id));
    let edits = StoredValue::new(0u32);
    let save = move || {
        let text = draft.get_untracked();
        if untrack(|| s.note_for(&character.id)) != text {
            s.set_note(&character.id, &text);
        }
    };
    on_cleanup(save);
    let label_id = "notas-de-quem";
    view! {
        <div class="notes">
            <h3 id=label_id>{format!("Notas de {}", character.name)}</h3>
            <textarea
                node_ref=field
                rows="6"
                aria-labelledby=label_id
                placeholder="Anote ideias de matchup, okizeme, punições ou lembretes deste lutador..."
                prop:value=move || draft.get()
                on:input=move |e| {
                    draft.set(event_target_value(&e));
                    let edit = edits.get_value().wrapping_add(1);
                    edits.set_value(edit);
                    set_timeout(
                        move || {
                            // só a última tecla grava; se a gaveta fechou nesse meio-tempo, já está gravado
                            if edits.try_get_value() == Some(edit) {
                                save();
                            }
                        },
                        SAVE_DELAY,
                    );
                }
                on:blur=move |_| save()
            />
        </div>
    }
}
