use leptos::html::Main;
use leptos::prelude::*;
use sf6_core::progress::{NotationMode, Progress, toggle_learned, with_last_character, with_last_combo};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageId {
    Inicio,
    Controles,
    Personagens,
    Personagem,
    Combos,
    Treino,
}

/// Telas do menu, na ordem dos atalhos 1–5.
pub const NAV_ITEMS: [(PageId, &str); 5] = [
    (PageId::Inicio, "Início"),
    (PageId::Controles, "Controles"),
    (PageId::Personagens, "Personagens"),
    (PageId::Combos, "Combos"),
    (PageId::Treino, "Treino"),
];

/// `target` é o id do personagem (página do personagem/combos) ou do combo (treino).
pub type Route = (PageId, Option<String>);

#[derive(Clone, Copy)]
pub struct AppState {
    pub progress: RwSignal<Progress>,
    pub route: RwSignal<Route>,
    pub main_ref: NodeRef<Main>,
}

impl AppState {
    pub fn go(&self, page: PageId, target: Option<String>) {
        if page == PageId::Personagem
            && let Some(id) = &target
        {
            self.progress.update(|p| *p = with_last_character(p, id));
        }
        self.route.set((page, target));
        if let Some(main) = self.main_ref.get_untracked() {
            main.set_scroll_top(0);
            let _ = main.focus();
        }
    }

    pub fn is_learned(&self, combo_id: &str) -> bool {
        self.progress.with(|p| p.learned.iter().any(|x| x == combo_id))
    }

    pub fn toggle(&self, combo_id: &str) {
        self.progress.update(|p| *p = toggle_learned(p, combo_id));
    }

    pub fn set_notation(&self, notation: NotationMode) {
        self.progress.update(|p| p.notation = notation);
    }

    pub fn set_last_combo(&self, combo_id: &str) {
        if self.progress.with_untracked(|p| p.last_combo.as_deref() != Some(combo_id)) {
            self.progress.update(|p| *p = with_last_combo(p, combo_id));
        }
    }

    pub fn page(&self) -> PageId {
        self.route.with(|r| r.0)
    }
}

pub fn use_app() -> AppState {
    expect_context::<AppState>()
}
