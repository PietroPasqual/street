use leptos::prelude::*;
use sf6_core::data::Character;

use crate::state::use_app;

/// Na página do lutador: abrir a ficha contra ele, a geral dele e as que já existem.
#[component]
pub fn SheetLinks(character: &'static Character) -> impl IntoView {
    let s = use_app();
    s.load_sheets();
    let me = untrack(|| s.me_against(character));
    let name = &character.name;
    let known = move || {
        let mine = |c: Option<&'static Character>| c.is_some_and(|c| c.id == character.id);
        s.sheet_pairs().into_iter().filter(|&(a, b)| mine(Some(a)) || mine(b)).collect::<Vec<_>>()
    };
    view! {
        <section class="block" aria-labelledby="fichas-titulo">
            <h2 id="fichas-titulo">"Fichas de matchup"</h2>
            <ul class="sheet__links">
                {move || known().into_iter().map(|(a, b)| {
                    let label = b.map_or_else(|| format!("{}, geral", a.name), |b| format!("{} contra {}", a.name, b.name));
                    view! {
                        <li><button type="button" class="link" on:click=move |_| s.open_sheet(a, b)>{label}</button></li>
                    }
                }).collect_view()}
            </ul>
            <div class="sheet__open">
                <button
                    type="button"
                    class="btn btn--secondary btn--small"
                    on:click=move |_| s.open_sheet(me, Some(character))
                >
                    {format!("Vou enfrentar {name}")}
                </button>
                <button
                    type="button"
                    class="btn btn--secondary btn--small"
                    on:click=move |_| s.open_sheet(character, None)
                >
                    {format!("Eu jogo de {name}")}
                </button>
            </div>
        </section>
    }
}
