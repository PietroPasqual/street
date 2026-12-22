use leptos::prelude::*;
use sf6_core::data::{content_for, monogram};
use sf6_core::games::GAMES;

use crate::state::use_app;

/// O app leva os retratos oficiais? A forma `sem-arte` é compilada sem eles.
pub const OFFICIAL_ART: bool = cfg!(not(feature = "sem-arte"));

/// A imagem oficial ou, se a pessoa preferir ou o app não a levar, as iniciais na cor do lutador.
/// Decorativa nos dois casos: o nome sempre está em texto ao lado.
fn art(kind: &'static str, id: String, class: &'static str, game: Option<&'static str>) -> impl IntoView {
    let s = use_app();
    let here = game.unwrap_or_else(|| s.current_game().id);
    let plain = Memo::new(move |_| !OFFICIAL_ART || s.hud.with(|h| h.monogram));
    move || {
        if plain.get() {
            let fighter = content_for(here).get_character(&id);
            // no cartão de um jogo, a sigla e a cor são as dele
            let text = match game.and_then(|g| GAMES.iter().find(|x| x.id == g)) {
                Some(g) if g.short.contains(' ') => monogram(g.short),
                Some(g) => g.short.to_owned(),
                None => fighter.map(|c| monogram(&c.name)).unwrap_or_default(),
            };
            let color = fighter.filter(|_| game.is_none()).map_or("var(--accent)", |c| c.color.as_str());
            let style = format!("--fighter: {color}; --letters: {};", text.chars().count());
            return view! {
                <span class=format!("{class} monogram") style=style aria-hidden="true">
                    <span class="monogram__text">{text}</span>
                </span>
            }
            .into_any();
        }
        let size = (kind == "icons").then_some("160");
        view! {
            <img
                class=class
                src=format!("art/{here}/{kind}/{id}.webp")
                alt=""
                width=size
                height=size
                loading="lazy"
                decoding="async"
                draggable="false"
            />
        }
        .into_any()
    }
}

/// Retrato oficial do lutador (arte da Capcom, da Bandai Namco ou da Arc System Works, ver README).
#[component]
pub fn Portrait(id: String, class: &'static str, #[prop(optional)] game: Option<&'static str>) -> impl IntoView {
    art("portraits", id, class, game)
}

/// Rosto do lutador, recortado como no seletor de personagens.
#[component]
pub fn Face(id: String, class: &'static str) -> impl IntoView {
    art("icons", id, class, None)
}
