use leptos::prelude::*;
use sf6_core::data::Character;
use sf6_core::filters::mains_first;

use crate::components::art::OFFICIAL_ART;
use crate::state::use_app;

/// Opções de um seletor de personagem (`select.fighters`), cada uma com o rosto, e os mains num grupo próprio no topo.
#[component]
pub fn CharacterOptions(characters: Vec<&'static Character>, #[prop(into)] selected: Signal<String>) -> impl IntoView {
    let s = use_app();
    let game = s.current_game().id;
    // só a imagem: as iniciais são texto e entrariam no nome da opção
    let faces = Memo::new(move |_| OFFICIAL_ART && !s.hud.with(|h| h.monogram));
    let option = move |c: &'static Character| {
        let id = c.id.clone();
        let face = faces.get().then(|| {
            let src = format!("art/{game}/icons/{}.webp", c.id);
            view! { <img class="pick__face" src=src alt="" loading="lazy" decoding="async" /> }
        });
        view! {
            <option value=c.id.clone() prop:selected=move || selected.get() == id>
                {face}
                {c.name.clone()}
            </option>
        }
    };
    move || {
        let favorites = s.progress.with(|p| p.favorites.clone());
        let list = mains_first(characters.iter().copied(), &favorites);
        let n = list.iter().take_while(|c| favorites.contains(&c.id)).count();
        if n == 0 {
            return list.into_iter().map(option).collect_view().into_any();
        }
        let (mains, rest) = list.split_at(n);
        view! {
            <optgroup label="Mains">{mains.iter().copied().map(option).collect_view()}</optgroup>
            <optgroup label="Elenco">{rest.iter().copied().map(option).collect_view()}</optgroup>
        }
        .into_any()
    }
}
