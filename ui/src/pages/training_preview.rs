use leptos::prelude::*;
use sf6_core::data::{Character, Combo, Content};
use sf6_core::filters::{by_difficulty, ladder_neighbors};
use sf6_core::hud::Mode;

use crate::components::character_options::CharacterOptions;
use crate::components::compact_button::{Compact, CompactButton, CompactHud, CompactLook, HudButton};
use crate::components::icon::IconName;
use crate::components::input_string::InputString;
use crate::components::ladder_nav::LadderNav;
use crate::components::notes::NotesButton;
use crate::state::{AppState, InView, use_app};

fn with_combos(content: &'static Content) -> impl Iterator<Item = &'static Character> {
    content.characters().iter().filter(|c| !c.combos.is_empty())
}

fn character(content: &'static Content, id: &str) -> &'static Character {
    with_combos(content)
        .find(|c| c.id == id)
        .or_else(|| with_combos(content).next())
        .expect("há personagens com combos")
}

fn combo_of(s: AppState, ch: &'static Character, id: &str) -> &'static Combo {
    let found = s.find_combo(id).filter(|(who, _)| who.id == ch.id).map(|(_, combo)| combo);
    found.unwrap_or_else(|| by_difficulty(&ch.combos)[0])
}

/// Lutador e combo onde o Treino abre: o pedido, se for deste jogo; senão o primeiro.
fn first_combo(s: AppState, content: &'static Content, id: Option<&str>) -> (String, String) {
    if let Some((fighter, combo)) = id.and_then(|id| untrack(|| s.find_combo(id))) {
        return (fighter.id.clone(), combo.id.clone());
    }
    let first = character(content, "");
    (first.id.clone(), by_difficulty(&first.combos)[0].id.clone())
}

/// Treino de um jogo cuja leitura de comandos ainda não chegou: escolhe o combo e mostra em tamanho grande.
#[component]
pub fn TrainingPreview(initial_combo: Option<String>) -> impl IntoView {
    let s = use_app();
    let content = s.content();
    let game = s.current_game();
    let (first_char, first_combo) = first_combo(s, content, initial_combo.as_deref());
    let character_id = RwSignal::new(first_char);
    let combo_id = RwSignal::new(first_combo);

    let current = move || combo_of(s, character(content, &character_id.get()), &combo_id.get());
    let current_id = Memo::new(move |_| current().id.clone());
    let compact = Compact::new(Mode::Train.into());
    let next_combo = move || {
        let combos = by_difficulty(untrack(|| s.combos_of(character(content, &character_id.get()))));
        let next = ladder_neighbors(&combos, &current_id.get_untracked()).1.unwrap_or(combos[0]);
        combo_id.set(next.id.clone());
    };
    let learned = move || s.is_learned(&current_id.get());

    // da próxima vez, o Treino abre neste combo
    Effect::new(move |_| s.set_last_combo(&current_id.get()));
    // de quem é a nota e que siglas a gaveta explica primeiro
    Effect::new(move |_| {
        let fighter = character(content, &character_id.get());
        s.in_view.set(Some(InView { fighter, input: Some(current().input_for(s.control_mode())) }));
    });
    on_cleanup(move || s.in_view.set(None));

    view! {
        <div class="page training">
            <header class="page__header training__header">
                <h1>"Treino"</h1>
                <p class="page__lede">
                    {format!(
                        "A leitura dos comandos do {} chega na próxima versão. Por enquanto, escolha um combo e treine no Training Mode do jogo.",
                        game.name,
                    )}
                </p>
            </header>

            <form class="filters training__pick" on:submit=|e| e.prevent_default()>
                <label>
                    <span>"Personagem"</span>
                    <select on:change=move |e| {
                        let next = character(content, &event_target_value(&e));
                        character_id.set(next.id.clone());
                        combo_id.set(by_difficulty(&next.combos)[0].id.clone());
                    }>
                        <CharacterOptions
                            characters=with_combos(content).collect()
                            selected=Signal::derive(move || character(content, &character_id.get()).id.clone())
                        />
                    </select>
                </label>
                <label>
                    <span>"Combo"</span>
                    <select on:change=move |e| combo_id.set(event_target_value(&e))>
                        {move || {
                            by_difficulty(s.combos_of(character(content, &character_id.get())))
                                .into_iter()
                                .map(|c| {
                                    let id = c.id.clone();
                                    view! {
                                        <option value=c.id.clone() prop:selected=move || current_id.get() == id>
                                            {c.name.clone()}
                                        </option>
                                    }
                                })
                                .collect_view()
                        }}
                    </select>
                </label>
                <LadderNav
                    ladder=Signal::derive(move || by_difficulty(s.combos_of(character(content, &character_id.get()))))
                    combo_id=current_id
                    on_pick=move |id| combo_id.set(id)
                />
            </form>

            <section class="board preview" aria-label="Combo escolhido">
                {move || {
                    let combo = current();
                    let mode = s.control_mode();
                    let modern = combo.is_modern_in(mode);
                    view! {
                        <h2 class="preview__name">{combo.name.clone()}</h2>
                        <InputString input=combo.input_for(mode).to_string() large=true modern=modern />
                        {(mode == sf6_core::progress::ControlMode::Modern)
                            .then(|| combo.modern_gap(game.modern_label))
                            .flatten()
                            .map(|gap| view! { <p class="combo__gap">{gap}</p> })}
                        <p class="preview__tip">{combo.tip.clone()}</p>
                    }
                }}
                <div class="board__actions">
                    <button
                        type="button"
                        class="btn btn--learn"
                        aria-pressed=move || learned().to_string()
                        on:click=move |_| s.toggle(&current_id.get_untracked())
                    >
                        {move || if learned() { "Aprendido" } else { "Marcar como aprendido" }}
                    </button>
                    <CompactButton compact=compact />
                    <NotesButton />
                </div>
                <CompactLook />
            </section>

            <CompactHud
                compact=compact
                mode=Mode::Train
                actions=move || view! {
                    <HudButton label="Próximo combo" icon=IconName::Next on_click=move |()| next_combo() />
                }
            >
                <div class="hud__plate">
                    {move || {
                        let combo = current();
                        let mode = s.control_mode();
                        let modern = combo.is_modern_in(mode);
                        view! {
                            <div class="hud__row hud__row--text">
                                <InputString input=combo.input_for(mode).to_string() modern=modern />
                            </div>
                            <p class="hud__line hud__line--name">{combo.name.clone()}</p>
                        }
                    }}
                </div>
            </CompactHud>
        </div>
    }
}
