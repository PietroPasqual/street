use leptos::prelude::*;

use crate::components::icon::{BrandMark, Icon, IconName};
use crate::components::switches::{ControlSwitch, NotationSwitch};
use crate::state::{Overlay, PageId, use_app};
use crate::update;

pub fn icon_for(page: PageId) -> IconName {
    match page {
        PageId::Inicio | PageId::Jogos | PageId::Quiz => IconName::Home,
        PageId::Controles => IconName::Pad,
        PageId::Personagens | PageId::Personagem => IconName::Fighter,
        PageId::Combos => IconName::Combos,
        PageId::Treino => IconName::Target,
        PageId::Frames => IconName::Rhythm,
        PageId::Fichas => IconName::Note,
    }
}

#[component]
pub fn Sidebar() -> impl IntoView {
    let s = use_app();
    let active = move || match s.page() {
        PageId::Personagem | PageId::Fichas => PageId::Personagens,
        p => p,
    };
    let level = move || s.progress.with(|p| p.level);
    let game_tag = move || s.game.get().map(|g| format!("para {}", g.name)).unwrap_or_default();
    let items = move || {
        s.nav_items()
            .iter()
            .enumerate()
            .map(|(i, &(id, label))| {
                let n = i + 1;
                view! {
                    <button
                        type="button"
                        class="nav__item"
                        aria-current=move || (active() == id).then_some("page")
                        aria-keyshortcuts=n.to_string()
                        data-tip=format!("Atalho: {n}")
                        on:click=move |_| s.go(id, None)
                    >
                        <Icon name=icon_for(id) />
                        <span class="nav__label">{label}</span>
                        <kbd class="nav__key" aria-hidden="true">
                            {n}
                        </kbd>
                    </button>
                }
            })
            .collect_view()
    };
    view! {
        <aside class="sidebar">
            <div class="brand">
                <BrandMark />
                <span class="brand__text">
                    <span class="brand__name">"Hit Confirm"</span>
                    <span class="brand__tag">{game_tag}</span>
                </span>
            </div>
            <button
                type="button"
                class="find"
                aria-keyshortcuts="Control+K"
                aria-haspopup="dialog"
                on:click=move |_| s.open_overlay(Overlay::Palette)
            >
                <Icon name=IconName::Search />
                <span class="find__label">"Buscar em tudo"</span>
                <kbd class="nav__key" aria-hidden="true">"Ctrl K"</kbd>
            </button>
            <nav aria-label="Seções">{items}</nav>
            <div class="notation" role="group" aria-labelledby="notation-label">
                <span id="notation-label" class="notation__label">
                    "Mostrar comandos em"
                </span>
                <NotationSwitch />
            </div>
            {move || {
                s.current_game().has_modern.then(|| view! {
                    <div class="notation" role="group" aria-labelledby="control-mode-label">
                        <span id="control-mode-label" class="notation__label">
                            "Combos no controle"
                        </span>
                        <ControlSwitch />
                    </div>
                })
            }}
            <div class="sidebar__game">
                {move || level().map(|l| view! { <p class="sidebar__level">"Seu nível: "{l.label()}</p> })}
                <div class="sidebar__links">
                    <button type="button" class="link" on:click=move |_| s.go(PageId::Quiz, None)>
                        {move || if level().is_some() { "Refazer quiz" } else { "Fazer o quiz" }}
                    </button>
                    <button type="button" class="link" on:click=move |_| s.go(PageId::Jogos, None)>
                        "Trocar jogo"
                    </button>
                    <button
                        type="button"
                        class="link"
                        aria-haspopup="dialog"
                        on:click=move |_| s.open_overlay(Overlay::Backup)
                    >
                        "Backup"
                    </button>
                </div>
            </div>
            {move || {
                let version = s.updates.with(|u| u.newer(update::CURRENT).map(str::to_owned))?;
                Some(view! {
                    <p class="aside update">
                        {format!("Saiu a versão {version}.")}
                        <button
                            type="button"
                            class="link"
                            data-tip="Abre a página de downloads no navegador"
                            on:click=move |_| update::open_page()
                        >
                            "Ver e baixar"
                        </button>
                    </p>
                })
            }}
            <p class="sidebar__foot">
                {move || {
                    format!("Conteúdo de referência: {}. Confira no Training Mode.", s.current_game().reference)
                }}
            </p>
        </aside>
    }
}
