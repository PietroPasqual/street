use std::collections::HashSet;

use leptos::prelude::*;
use sf6_core::data::{
    ComboWithCharacter, Resource, Situation, difficulty_label, normalize, resource_label, situation_label,
};
use sf6_core::filters::{ComboFilter, filter_combos};

use crate::components::combo_row::ComboRow;
use crate::state::{CombosView, use_app};

#[component]
pub fn Combos(initial_character: Option<String>) -> impl IntoView {
    let s = use_app();
    let content = s.content();
    let game = s.current_game();
    // filtros de antes, a menos que a tela tenha sido aberta já para um lutador
    let start = match initial_character {
        Some(character) => CombosView { character, ..CombosView::default() },
        None => s.views.with_value(|v| v.combos.clone()),
    };
    let character_id = RwSignal::new(start.character);
    let difficulty = RwSignal::new(start.difficulty);
    let resource = RwSignal::new(start.resource);
    let situation = RwSignal::new(start.situation);
    let only_pending = RwSignal::new(start.only_pending);
    let only_mains = RwSignal::new(start.only_mains);
    let query = RwSignal::new(start.query);
    Effect::new(move |_| {
        let now = CombosView {
            character: character_id.get(),
            difficulty: difficulty.get(),
            resource: resource.get(),
            situation: situation.get(),
            only_pending: only_pending.get(),
            only_mains: only_mains.get(),
            query: query.get(),
        };
        s.views.update_value(|v| v.combos = now);
    });

    let shown = Memo::new(move |_| {
        let only = only_pending.get();
        let mains_only = only_mains.get();
        let learned: HashSet<String> = if only {
            s.learned_set.get()
        } else {
            HashSet::new()
        };
        let mains: HashSet<String> = if mains_only {
            s.progress.with(|p| p.favorites.iter().cloned().collect())
        } else {
            HashSet::new()
        };
        let q = normalize(&query.get());
        let f = ComboFilter {
            character_id: Some(character_id.get()).filter(|x| !x.is_empty()),
            difficulty: difficulty.get().parse().ok(),
            resource: Resource::from_id(&resource.get()),
            situation: Situation::from_id(&situation.get()),
            only_pending: only,
        };
        filter_combos(content.all_combos(), &f, &learned)
            .into_iter()
            .filter(|c| !mains_only || mains.contains(&c.character_id))
            .filter(|c| {
                q.is_empty()
                    || normalize(&c.combo.name).contains(&q)
                    || normalize(&c.combo.input).contains(&q)
                    || c.combo.modern_input.as_deref().is_some_and(|m| normalize(m).contains(&q))
                    || content.get_character(&c.character_id).is_some_and(|ch| normalize(&ch.name).contains(&q))
            })
            .collect::<Vec<&'static ComboWithCharacter>>()
    });
    let filtering = move || {
        !character_id.with(String::is_empty)
            || !difficulty.with(String::is_empty)
            || !resource.with(String::is_empty)
            || !situation.with(String::is_empty)
            || !query.with(String::is_empty)
            || only_pending.get()
            || only_mains.get()
    };
    let reset = move |_| {
        character_id.set(String::new());
        difficulty.set(String::new());
        resource.set(String::new());
        situation.set(String::new());
        query.set(String::new());
        only_pending.set(false);
        only_mains.set(false);
    };
    let option = move |signal: RwSignal<String>, value: String, label: String| {
        let v = value.clone();
        view! { <option value=value prop:selected=move || signal.get() == v>{label}</option> }
    };

    view! {
        <div class="page">
            <header class="page__header">
                <h1>"Combos"</h1>
                <p class="page__lede">
                    "Filtre por personagem, pelo que o combo gasta e pelo momento da luta. Marque os que você já executa com consistência."
                </p>
            </header>

            <form class="filters" on:submit=|e| e.prevent_default()>
                <label>
                    <span>"Buscar"</span>
                    <input
                        type="search"
                        placeholder="Nome, golpe ou lutador"
                        prop:value=move || query.get()
                        on:input=move |e| query.set(event_target_value(&e))
                    />
                </label>
                <label>
                    <span>"Personagem"</span>
                    <select on:change=move |e| character_id.set(event_target_value(&e))>
                        {option(character_id, String::new(), "Todos".into())}
                        {content.characters().iter().map(|c| option(character_id, c.id.clone(), c.name.clone())).collect_view()}
                    </select>
                </label>
                <label>
                    <span>"Dificuldade"</span>
                    <select on:change=move |e| difficulty.set(event_target_value(&e))>
                        {option(difficulty, String::new(), "Todas".into())}
                        {[1u8, 2, 3].map(|d| option(difficulty, d.to_string(), difficulty_label(d).into())).collect_view()}
                    </select>
                </label>
                <label>
                    <span>"Recurso"</span>
                    <select on:change=move |e| resource.set(event_target_value(&e))>
                        {option(resource, String::new(), "Qualquer".into())}
                        {game.resources.iter().map(|&r| option(resource, r.id().into(), resource_label(r).into())).collect_view()}
                    </select>
                </label>
                <label>
                    <span>"Situação"</span>
                    <select on:change=move |e| situation.set(event_target_value(&e))>
                        {option(situation, String::new(), "Qualquer".into())}
                        {Situation::ALL.map(|x| option(situation, x.id().into(), situation_label(x).into())).collect_view()}
                    </select>
                </label>
                <label class="check">
                    <input
                        type="checkbox"
                        prop:checked=move || only_pending.get()
                        on:change=move |e| only_pending.set(event_target_checked(&e))
                    />
                    <span>"Só os que faltam"</span>
                </label>
                <label class="check">
                    <input
                        type="checkbox"
                        prop:checked=move || only_mains.get()
                        on:change=move |e| only_mains.set(event_target_checked(&e))
                    />
                    <span>"Só meus mains"</span>
                </label>
            </form>

            <div class="count">
                <p aria-live="polite">
                    {move || {
                        let n = shown.with(Vec::len);
                        format!("{n} {}", if n == 1 { "combo" } else { "combos" })
                    }}
                </p>
                // com a lista vazia o botão aparece no aviso abaixo, não duas vezes
                <Show when=move || filtering() && shown.with(|v| !v.is_empty())>
                    <button type="button" class="link" on:click=reset>"Limpar filtros"</button>
                </Show>
            </div>

            <Show
                when=move || shown.with(|v| !v.is_empty())
                fallback=move || {
                    view! {
                        <div class="empty">
                            <p>
                                <strong>"Nenhum combo encontrado"</strong>
                                " com esses filtros."
                            </p>
                            <button type="button" class="link" on:click=reset>"Limpar filtros"</button>
                        </div>
                    }
                }
            >
                <ul class="combos">
                    <For each=move || shown.get() key=|c| c.combo.id.clone() let:c>
                        <ComboRow combo=&c.combo character=content.get_character(&c.character_id) />
                    </For>
                </ul>
            </Show>
        </div>
    }
}
