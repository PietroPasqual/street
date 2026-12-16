use leptos::prelude::*;

/// Retrato oficial do lutador (arte da Capcom, ver README). Decorativo: o nome sempre está em texto ao lado.
#[component]
pub fn Portrait(id: String, class: &'static str) -> impl IntoView {
    view! {
        <img class=class src=format!("art/portraits/{id}.webp") alt="" loading="lazy" decoding="async" draggable="false" />
    }
}

/// Rosto do lutador, recortado como no seletor de personagens.
#[component]
pub fn Face(id: String, class: &'static str) -> impl IntoView {
    view! {
        <img
            class=class
            src=format!("art/icons/{id}.webp")
            alt=""
            width="160"
            height="160"
            loading="lazy"
            decoding="async"
            draggable="false"
        />
    }
}
