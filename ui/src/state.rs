use leptos::html::Main;
use leptos::prelude::*;
use sf6_core::games::{GAME_KEY, Game};
use sf6_core::progress::{NotationMode, Progress, toggle_learned, with_last_character, with_last_combo, with_level};
use sf6_core::quiz::Level;

use crate::storage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageId {
    Inicio,
    Controles,
    Personagens,
    Personagem,
    Combos,
    Treino,
    /// Escolha do jogo de luta (tela cheia, sem menu).
    Jogos,
    /// Quiz de nível (tela cheia, sem menu).
    Quiz,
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
    /// Jogo escolhido; `None` até a pessoa passar pela tela de escolha.
    pub game: RwSignal<Option<&'static Game>>,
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

    pub fn set_level(&self, level: Level) {
        self.progress.update(|p| *p = with_level(p, level));
    }

    /// Grava o jogo e segue para o quiz (primeira vez) ou direto para o início.
    pub fn choose_game(&self, game: &'static Game) {
        storage::set(GAME_KEY, game.id);
        self.game.set(Some(game));
        let next = if self.progress.with_untracked(|p| p.level.is_none()) { PageId::Quiz } else { PageId::Inicio };
        self.go(next, None);
    }

    /// Telas sem menu lateral e sem atalhos 1–5.
    pub fn full_screen(&self) -> bool {
        matches!(self.page(), PageId::Jogos | PageId::Quiz)
    }
}

pub fn use_app() -> AppState {
    expect_context::<AppState>()
}
