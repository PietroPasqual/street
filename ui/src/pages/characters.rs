use leptos::prelude::*;
use sf6_core::data::{Character, difficulty_label, normalize};
use sf6_core::filters::mains_first;

use crate::components::art::Portrait;
use crate::components::main_button::MainButton;
use crate::state::{PageId, use_app};

#[component]
pub fn Characters() -> impl IntoView {
    let s = use_app();
    let content = s.content();
    let supers = s.current_game().supers_title;
    // a busca de antes continua lá ao voltar de um lutador
    let query = RwSignal::new(s.views.with_value(|v| v.characters_query.clone()));
    Effect::new(move |_| {
        let q = query.get();
        s.views.update_value(|v| v.characters_query = q);
    });
    let shown = move || {
        let q = normalize(&query.get());
        let found = content
            .characters()
            .iter()
            .filter(|c| q.is_empty() || normalize(&c.name).contains(&q) || normalize(&c.archetype).contains(&q));
        // mains no topo do elenco
        s.progress.with(|p| mains_first(found, &p.favorites)).into_iter().collect::<Vec<&'static Character>>()
    };

    view! {
        <div class="page page--roster">
            <header class="page__header">
                <h1>"Personagens"</h1>
                <p class="page__lede">
                    {format!("Escolha um lutador para ver golpes especiais, {supers}, plano de jogo e combos.")}
                </p>
            </header>
            <label class="search">
                <span>"Buscar personagem"</span>
                <input
                    type="search"
                    prop:value=move || query.get()
                    on:input=move |e| query.set(event_target_value(&e))
                    placeholder="Nome ou estilo, ex.: agarrador"
                />
            </label>
            {move || {
                shown()
                    .is_empty()
                    .then(|| {
                        view! {
                            <p class="empty">
                                {format!(
                                    "Nenhum personagem com “{}”. Tente o nome ou um estilo, como zoneador.",
                                    query.get(),
                                )}
                            </p>
                        }
                    })
            }}
            <div class="select">
                <ul class="roster" aria-label="Elenco">
                    <For each=shown key=|c| c.id.clone() let:c>
                        <li
                            class="roster__item"
                            data-anchor=c.id.clone()
                            style=format!("--fighter: {};", c.color)
                        >
                            <button
                                type="button"
                                class="tile"
                                on:click=move |_| s.go(PageId::Personagem, Some(c.id.clone()))
                            >
                                <span class="tile__frame" aria-hidden="true">
                                    <span class="tile__art">
                                        <Portrait id=c.id.clone() class="tile__portrait" />
                                    </span>
                                </span>
                                <span class="tile__name">{c.name.clone()}</span>
                                <span class="tile__arch">{c.archetype.clone()}</span>
                                <span class="tile__meta">
                                    <span class=format!("diff diff--{}", c.difficulty)>
                                        {difficulty_label(c.difficulty)}
                                    </span>
                                    <span>{c.release.clone()}</span>
                                </span>
                                {(!c.combos.is_empty()).then(|| view! { <TileProgress character=c /> })}
                            </button>
                            <MainButton character=c compact=true />
                        </li>
                    </For>
                </ul>
            </div>
        </div>
    }
}

#[component]
fn TileProgress(character: &'static Character) -> impl IntoView {
    let s = use_app();
    let total = character.combos.len();
    let done = move || character.combos.iter().filter(|x| s.is_learned(&x.id)).count();
    view! {
        <span class="tile__progress">
            <span class="tile__meter" aria-hidden="true">
                <span style=move || format!("width: {}%;", done() as f64 / total as f64 * 100.0)></span>
            </span>
            <span>{move || format!("{}/{total} combos", done())}</span>
        </span>
    }
}
