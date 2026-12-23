use leptos::prelude::*;

use crate::components::modal::Modal;
use crate::state::{AppState, use_app};

pub fn upcoming_title(s: AppState) -> String {
    format!("Próximas atualizações do {}", s.current_game().name)
}

/// Janela com todas as novidades anunciadas do jogo e o aviso de que patches mudam combos.
#[component]
pub fn UpcomingDialog() -> impl IntoView {
    let s = use_app();
    let title = upcoming_title(s);
    let upcoming = s.content().upcoming();
    let items = upcoming
        .items
        .iter()
        .map(|u| {
            view! {
                <li class="aside upcoming__item">
                    <span class="upcoming__when">{u.when.clone()}</span>
                    <strong class="upcoming__title">{u.title.clone()}</strong>
                    <span class="upcoming__text">{u.text.clone()}</span>
                </li>
            }
        })
        .collect_view();
    view! {
        <Modal class="upcoming" title=title.clone()>
            <p class="modal__lede">{format!("Anúncios oficiais conferidos em {}.", upcoming.checked)}</p>
            <ul class="upcoming__list" aria-label=title>{items}</ul>
            <p class="aside aside--warn upcoming__note">
                <strong>"Os combos podem mudar. "</strong>
                {upcoming.note.clone()}
            </p>
        </Modal>
    }
}
