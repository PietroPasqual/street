use leptos::prelude::*;
use sf6_core::data::Character;
use sf6_core::filters::mains_first;

use crate::state::use_app;

fn option(c: &'static Character, selected: Signal<String>) -> impl IntoView {
    let id = c.id.clone();
    view! { <option value=c.id.clone() prop:selected=move || selected.get() == id>{c.name.clone()}</option> }
}

/// Opções de um seletor de personagem com os mains num grupo próprio no topo.
#[component]
pub fn CharacterOptions(characters: Vec<&'static Character>, #[prop(into)] selected: Signal<String>) -> impl IntoView {
    let s = use_app();
    move || {
        let favorites = s.progress.with(|p| p.favorites.clone());
        let list = mains_first(characters.iter().copied(), &favorites);
        let n = list.iter().take_while(|c| favorites.contains(&c.id)).count();
        if n == 0 {
            return list.into_iter().map(|c| option(c, selected)).collect_view().into_any();
        }
        let (mains, rest) = list.split_at(n);
        view! {
            <optgroup label="Mains">{mains.iter().map(|&c| option(c, selected)).collect_view()}</optgroup>
            <optgroup label="Elenco">{rest.iter().map(|&c| option(c, selected)).collect_view()}</optgroup>
        }
        .into_any()
    }
}
