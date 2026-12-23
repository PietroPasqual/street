use leptos::ev;
use leptos::html::Main;
use leptos::prelude::*;
use sf6_core::diary::{DIARY_KEY, load_diary, save_diary};
use sf6_core::games::{GAME_KEY, GAMES, load_game};
use sf6_core::history::{HISTORY_KEY, load_history, save_history};
use sf6_core::hud::{HUD_KEY, load_hud, save_hud};
use sf6_core::input::layout::Layout;
use sf6_core::own_combos::{OWN_KEY, OwnCombos};
use sf6_core::progress::{load_progress, save_progress};
use sf6_core::version::{UPDATE_KEY, Updates};
use wasm_bindgen::JsCast;

use crate::bridge;
use crate::components::backup::BackupDialog;
use crate::components::command_palette::{CommandPalette, opens_palette};
use crate::components::detail_drawer::DetailDrawer;
use crate::components::sidebar::Sidebar;
use crate::components::tip::Tip;
use crate::components::title_bar::TitleBar;
use crate::components::toasts::{ToastStack, Toasts};
use crate::components::upcoming::UpcomingDialog;
use crate::pages::{
    character_detail::CharacterDetail, characters::Characters, combos::Combos, controls::Controls, frame_lab::FrameLab,
    games::Games, home::Home, matchup::Matchup, quiz::Quiz, training::Training,
};
use crate::state::{AppState, CombosView, Overlay, PageId, ViewMemory, compact, saved_keys};
use crate::storage;
use crate::update;

/// Num campo de texto, o número é texto, não atalho.
fn typing(target: Option<web_sys::EventTarget>) -> bool {
    let Some(el) = target.and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()) else { return false };
    el.is_content_editable() || el.closest("input, select, textarea").ok().flatten().is_some()
}

/// O menu do botão direito do WebView (Recarregar, Salvar como...) não é do app. Ele só fica onde serve: num campo
/// ou com um texto selecionado, para copiar e colar.
fn own_context_menu() {
    let handle = window_event_listener(ev::contextmenu, |e| {
        let picked = window().get_selection().ok().flatten().is_some_and(|x| !x.is_collapsed());
        if !typing(e.target()) && !picked {
            e.prevent_default();
        }
    });
    on_cleanup(move || handle.remove());
}

/// Alguma janela de diálogo aberta: os atalhos do app esperam ela fechar.
fn dialog_open() -> bool {
    document().query_selector("dialog[open]").ok().flatten().is_some()
}

#[component]
pub fn App() -> impl IntoView {
    // sem jogo salvo (ou com um que ainda não está disponível), a primeira tela é a escolha
    let game = RwSignal::new(load_game(storage::get(GAME_KEY).as_deref()));
    // cada jogo tem seu progresso; sem escolha, vale o do SF6 (o de quem já usava o app)
    let progress_key = move || game.with_untracked(|g| g.unwrap_or(&GAMES[0]).progress_key);
    let progress = RwSignal::new(load_progress(storage::get(progress_key()).as_deref()));
    let first = if game.get_untracked().is_some() { PageId::Inicio } else { PageId::Jogos };
    let route = RwSignal::new((first, None));
    let main_ref = NodeRef::<Main>::new();
    let views = StoredValue::new(ViewMemory::default());
    let learned_set =
        Memo::new(move |_| progress.with(|p| p.learned.iter().cloned().collect::<std::collections::HashSet<String>>()));
    let hud = RwSignal::new(load_hud(storage::get(HUD_KEY).as_deref()));
    let state = AppState {
        progress,
        keys: RwSignal::new(saved_keys(Layout::of(game.get_untracked().unwrap_or(&GAMES[0]).id))),
        learned_set,
        route,
        game,
        main_ref,
        views,
        combos: RwSignal::new(CombosView::default()),
        in_view: RwSignal::new(None),
        overlay: RwSignal::new(None),
        opener: StoredValue::new_local(None),
        drawer: RwSignal::new(None),
        toasts: Toasts::default(),
        hud,
        history: RwSignal::new(load_history(storage::get(HISTORY_KEY).as_deref())),
        review: RwSignal::new(None),
        diary: RwSignal::new(load_diary(storage::get(DIARY_KEY).as_deref())),
        own: RwSignal::new(OwnCombos::load(storage::get(OWN_KEY).as_deref())),
        sheets: RwSignal::new(None),
        updates: RwSignal::new(Updates::load(storage::get(UPDATE_KEY).as_deref())),
    };
    provide_context(state);
    update::check(state);
    if bridge::available() {
        own_context_menu();
    }

    Effect::new(move |_| progress.with(|p| storage::set(progress_key(), &save_progress(p))));
    Effect::new(move |_| {
        state.history.with(|h| {
            if !h.is_empty() {
                storage::set(HISTORY_KEY, &save_history(h));
            }
        });
    });
    Effect::new(move |first: Option<()>| {
        let text = state.diary.with(save_diary);
        if first.is_some() {
            storage::set(DIARY_KEY, &text);
        }
    });
    // o tema do primeiro desenho vem do theme.js; daqui em diante ele acompanha o jogo escolhido
    Effect::new(move |_| {
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-game", state.current_game().id);
        }
    });

    Effect::new(move |first: Option<()>| {
        let prefs = hud.get();
        if first.is_some() {
            storage::set(HUD_KEY, &save_hud(&prefs));
        }
        if let Some(root) = document().document_element() {
            let _ = if prefs.calm { root.set_attribute("data-fx", "off") } else { root.remove_attribute("data-fx") };
        }
    });

    // Ctrl+K abre a busca em qualquer tela com menu, e Esc fecha a gaveta.
    // Atalhos 1–6 para as telas do menu. No Treino as teclas são do jogo; num campo, o número é texto;
    // na escolha de jogo e no quiz não há menu, então não há atalho.
    let keys = window_event_listener(ev::keydown, move |e| {
        if e.default_prevented() || e.repeat() || dialog_open() {
            return;
        }
        if opens_palette(&e) {
            if !untrack(|| state.full_screen()) && !compact() {
                e.prevent_default();
                state.open_overlay(Overlay::Palette);
            }
            return;
        }
        if e.key() == "Escape" && state.drawer.with_untracked(Option::is_some) {
            e.prevent_default();
            state.drawer.set(None);
            return;
        }
        if e.ctrl_key() || e.alt_key() || e.meta_key() || e.shift_key() {
            return;
        }
        let page = state.route.with_untracked(|r| r.0);
        if matches!(page, PageId::Treino | PageId::Jogos | PageId::Quiz) || typing(e.target()) {
            return;
        }
        let Ok(n) = e.key().parse::<usize>() else { return };
        if let Some(&(page, _)) = n.checked_sub(1).and_then(|i| untrack(|| state.nav_items()).get(i)) {
            e.prevent_default();
            state.go(page, None);
        }
    });
    on_cleanup(move || keys.remove());

    // só troca de tela quando a rota muda de verdade (clicar de novo no Treino não o reinicia)
    let current = Memo::new(move |_| route.get());

    // luz ambiente no topo da tela, na cor do lutador em foco (como a arte de capa no app do Xbox)
    let ambient = Memo::new(move |_| {
        let id = match current.get() {
            (PageId::Personagem, Some(id)) => Some(id),
            (PageId::Inicio, _) => progress.with(|p| p.last_character.clone()),
            _ => None,
        };
        id.and_then(|id| state.content().get_character(&id))
            .map_or_else(|| "var(--accent)".to_owned(), |c| c.color.clone())
    });

    view! {
        <div
            class="shell"
            class:shell--full=move || state.full_screen()
            inert=move || state.overlay.with(Option::is_some)
        >
            <Show when=move || !state.full_screen()>
                <Sidebar />
            </Show>
            <main
                class="main"
                node_ref=main_ref
                tabindex="-1"
                style=move || format!("--ambient: {};", ambient.get())
            >
                {move || {
                    let (page, target) = current.get();
                    match page {
                        PageId::Inicio => view! { <Home /> }.into_any(),
                        PageId::Controles => view! { <Controls /> }.into_any(),
                        PageId::Personagens => view! { <Characters /> }.into_any(),
                        PageId::Personagem => match target {
                            Some(id) => view! { <CharacterDetail id=id /> }.into_any(),
                            None => ().into_any(),
                        },
                        PageId::Combos => view! { <Combos initial_character=target /> }.into_any(),
                        PageId::Frames => view! { <FrameLab tab=target /> }.into_any(),
                        PageId::Fichas => view! { <Matchup pair=target /> }.into_any(),
                        PageId::Jogos => view! { <Games /> }.into_any(),
                        PageId::Quiz => view! { <Quiz /> }.into_any(),
                        PageId::Treino => {
                            let initial = target
                                .or_else(|| progress.with_untracked(|p| p.last_combo.clone()))
                                .or_else(|| untrack(|| state.first_main_combo()));
                            view! { <Training initial_combo=initial /> }.into_any()
                        }
                    }
                }}
            </main>
            <DetailDrawer />
        </div>
        // depois do app na ordem do Tab: quem usa o teclado chega primeiro ao que veio fazer
        <TitleBar />
        {move || {
            state.overlay.get().map(|overlay| match overlay {
                Overlay::Palette => view! { <CommandPalette /> }.into_any(),
                Overlay::Backup => view! { <BackupDialog /> }.into_any(),
                Overlay::Upcoming => view! { <UpcomingDialog /> }.into_any(),
            })
        }}
        <ToastStack toasts=state.toasts />
        <Tip />
    }
}
