use leptos::prelude::*;

use crate::state::use_app;

/// Jogo da arte: o pedido, ou o jogo em uso.
fn game_of(game: Option<&'static str>) -> &'static str {
    game.unwrap_or_else(|| use_app().current_game().id)
}

/// Retrato oficial do lutador (arte da Capcom ou da Arc System Works, ver README).
/// Decorativo: o nome sempre está em texto ao lado.
#[component]
pub fn Portrait(id: String, class: &'static str, #[prop(optional)] game: Option<&'static str>) -> impl IntoView {
    let game = game_of(game);
    view! {
        <img
            class=class
            src=format!("art/{game}/portraits/{id}.webp")
            alt=""
            loading="lazy"
            decoding="async"
            draggable="false"
        />
    }
}

/// Rosto do lutador, recortado como no seletor de personagens.
#[component]
pub fn Face(id: String, class: &'static str, #[prop(optional)] game: Option<&'static str>) -> impl IntoView {
    let game = game_of(game);
    view! {
        <img
            class=class
            src=format!("art/{game}/icons/{id}.webp")
            alt=""
            width="160"
            height="160"
            loading="lazy"
            decoding="async"
            draggable="false"
        />
    }
}
