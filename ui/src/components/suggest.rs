use leptos::ev::KeyboardEvent;
use leptos::html::Input;
use leptos::prelude::*;
use sf6_core::data::{Move, normalize};

use crate::components::input_string::InputString;

/// Quantas sugestões cabem na lista sem tapar o resto da tela.
const SHOWN: usize = 6;

/// Campo de comando que completa com os golpes de um lutador. Escolher é opcional: vale o que estiver escrito.
#[component]
pub fn Suggest(
    /// Id da lista; o do campo é o mesmo com `-campo` no fim.
    id: &'static str,
    label: &'static str,
    value: RwSignal<String>,
    max: usize,
    #[prop(into)] moves: Signal<Vec<&'static Move>>,
    #[prop(optional)] node_ref: NodeRef<Input>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let active = RwSignal::new(None::<usize>);
    let found = Memo::new(move |_| {
        let typed = value.get();
        let q = normalize(&typed);
        moves.with(|moves| {
            let hits = moves.iter().filter(|m| [&m.input, &m.name].iter().any(|x| normalize(x).contains(&q)));
            // já está escrito por inteiro: não há o que completar
            hits.filter(|m| m.input != typed).take(SHOWN).copied().collect::<Vec<_>>()
        })
    });
    let shown = Memo::new(move |_| open.get() && found.with(|f| !f.is_empty()));
    let pick = move |m: &'static Move| {
        value.set(m.input.clone());
        open.set(false);
        active.set(None);
    };
    let on_key = move |e: KeyboardEvent| {
        let n = found.with_untracked(Vec::len);
        let step = |by: usize| {
            let now = active.get_untracked().filter(|_| shown.get_untracked());
            active.set(Some(now.map_or(if by == 1 { 0 } else { n - 1 }, |i| (i + by) % n)));
            open.set(true);
        };
        match e.key().as_str() {
            "ArrowDown" if n > 0 => step(1),
            "ArrowUp" if n > 0 => step(n - 1),
            "Enter" => {
                let chosen = active.get_untracked().filter(|_| shown.get_untracked());
                let Some(m) = chosen.and_then(|i| found.with_untracked(|f| f.get(i).copied())) else { return };
                pick(m);
            }
            "Escape" if shown.get_untracked() => open.set(false),
            _ => return,
        }
        e.prevent_default();
    };
    let row = move |i: usize, m: &'static Move| {
        view! {
            <div
                id=format!("{id}-{i}")
                class="suggest__item"
                role="option"
                aria-selected=move || (active.get() == Some(i)).to_string()
                on:pointermove=move |_| active.set(Some(i))
                // o campo continua com o foco: sem isto, a lista fecharia antes do clique
                on:mousedown=|e| e.prevent_default()
                on:click=move |_| pick(m)
            >
                <InputString input=m.input.clone() />
                <span class="suggest__name">{m.name.clone()}</span>
            </div>
        }
    };
    view! {
        <div class="field suggest">
            <label for=format!("{id}-campo")>{label}</label>
            <input
                id=format!("{id}-campo")
                node_ref=node_ref
                type="text"
                role="combobox"
                maxlength=max.to_string()
                autocomplete="off"
                spellcheck="false"
                placeholder="Comando ou nome"
                aria-autocomplete="list"
                aria-controls=id
                aria-expanded=move || shown.get().to_string()
                aria-activedescendant=move || active.get().filter(|_| shown.get()).map(|i| format!("{id}-{i}"))
                prop:value=move || value.get()
                on:input=move |e| {
                    value.set(event_target_value(&e));
                    active.set(None);
                    open.set(true);
                }
                on:keydown=on_key
                on:click=move |_| open.set(true)
                on:blur=move |_| open.set(false)
            />
            <div id=id class="suggest__list" role="listbox" aria-label="Golpes" hidden=move || !shown.get()>
                {move || found.get().into_iter().enumerate().map(|(i, m)| row(i, m)).collect_view()}
            </div>
        </div>
    }
}
