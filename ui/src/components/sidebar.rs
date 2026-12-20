use leptos::prelude::*;
use sf6_core::progress::{ControlMode, NotationMode};

use crate::components::backup::BackupDialog;
use crate::components::icon::{BrandMark, Icon, IconName};
use crate::state::{NAV_ITEMS, PageId, use_app};

fn icon_for(page: PageId) -> IconName {
    match page {
        PageId::Inicio | PageId::Jogos | PageId::Quiz => IconName::Home,
        PageId::Controles => IconName::Pad,
        PageId::Personagens | PageId::Personagem => IconName::Fighter,
        PageId::Combos => IconName::Combos,
        PageId::Treino => IconName::Target,
    }
}

#[component]
pub fn Sidebar() -> impl IntoView {
    let s = use_app();
    let active = move || match s.page() {
        PageId::Personagem => PageId::Personagens,
        p => p,
    };
    let notation = move || s.progress.with(|p| p.notation);
    let control_mode = move || s.control_mode();
    let level = move || s.progress.with(|p| p.level);
    let game_tag = move || s.game.get().map(|g| format!("para {}", g.name)).unwrap_or_default();
    let items = NAV_ITEMS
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
                    title=format!("Atalho: {n}")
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
        .collect_view();
    view! {
        <aside class="sidebar">
            <div class="brand">
                <BrandMark />
                <span class="brand__text">
                    <span class="brand__name">"Hit Confirm"</span>
                    <span class="brand__tag">{game_tag}</span>
                </span>
            </div>
            <nav aria-label="Seções">{items}</nav>
            <div class="notation" role="group" aria-labelledby="notation-label">
                <span id="notation-label" class="notation__label">
                    "Mostrar comandos em"
                </span>
                <div class="segmented">
                    <button
                        type="button"
                        aria-pressed=move || (notation() == NotationMode::Arrows).to_string()
                        on:click=move |_| s.set_notation(NotationMode::Arrows)
                    >
                        "Setas"
                    </button>
                    <button
                        type="button"
                        aria-pressed=move || (notation() == NotationMode::Numpad).to_string()
                        on:click=move |_| s.set_notation(NotationMode::Numpad)
                    >
                        "Números"
                    </button>
                </div>
            </div>
            {move || {
                let g = s.current_game();
                g.has_modern.then(|| view! {
                    <div class="notation" role="group" aria-labelledby="control-mode-label">
                        <span id="control-mode-label" class="notation__label">
                            "Combos no controle"
                        </span>
                        <div class="segmented">
                            <button
                                type="button"
                                aria-pressed=move || (control_mode() == ControlMode::Classic).to_string()
                                on:click=move |_| s.set_control_mode(ControlMode::Classic)
                            >
                                "Clássico"
                            </button>
                            <button
                                type="button"
                                aria-pressed=move || (control_mode() == ControlMode::Modern).to_string()
                                on:click=move |_| s.set_control_mode(ControlMode::Modern)
                            >
                                {g.modern_label}
                            </button>
                        </div>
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
                    <BackupDialog />
                </div>
            </div>
            <p class="sidebar__foot">
                {move || {
                    format!("Conteúdo de referência: {}. Confira no Training Mode.", s.current_game().reference)
                }}
            </p>
        </aside>
    }
}
