use std::collections::HashSet;

use leptos::prelude::*;
use sf6_core::data::{
    ComboWithCharacter, Resource, Situation, difficulty_label, normalize, resource_label, situation_label,
};
use sf6_core::filters::{ComboFilter, filter_combos};
use sf6_core::mechanics::mechanics_for;

use crate::components::character_options::CharacterOptions;
use crate::components::combo_row::ComboRow;
use crate::state::{CombosView, use_app};

/// Uma lista de filtro; a primeira opção é a que não filtra nada.
fn filter_list(
    view: RwSignal<CombosView>,
    label: &'static str,
    any: &'static str,
    options: Vec<(String, String)>,
    get: fn(&CombosView) -> &str,
    set: fn(&mut CombosView, String),
) -> impl IntoView {
    let option = move |value: String, text: String| {
        let v = value.clone();
        view! { <option value=value prop:selected=move || view.with(|x| get(x) == v)>{text}</option> }
    };
    view! {
        <label>
            <span>{label}</span>
            <select on:change=move |e| view.update(|v| set(v, event_target_value(&e)))>
                {option(String::new(), any.into())}
                {options.into_iter().map(|(value, text)| option(value, text)).collect_view()}
            </select>
        </label>
    }
}

fn filter_check(
    view: RwSignal<CombosView>,
    label: &'static str,
    get: fn(&CombosView) -> bool,
    set: fn(&mut CombosView, bool),
) -> impl IntoView {
    view! {
        <label class="check">
            <input
                type="checkbox"
                prop:checked=move || view.with(get)
                on:change=move |e| view.update(|v| set(v, event_target_checked(&e)))
            />
            <span>{label}</span>
        </label>
    }
}

#[component]
pub fn Combos(initial_character: Option<String>) -> impl IntoView {
    let s = use_app();
    let content = s.content();
    let game = s.current_game();
    let mechanics = mechanics_for(game.id);
    let view = s.combos;
    // aberta já para um lutador: os filtros de antes não valem
    if let Some(character) = initial_character {
        view.set(CombosView { character, ..CombosView::default() });
    }

    let shown = Memo::new(move |_| {
        view.with(|v| {
            let learned: HashSet<String> = if v.only_pending { s.learned_set.get() } else { HashSet::new() };
            let mains: HashSet<String> =
                if v.only_mains { s.progress.with(|p| p.favorites.iter().cloned().collect()) } else { HashSet::new() };
            let q = normalize(&v.query);
            let f = ComboFilter {
                character_id: Some(v.character.clone()).filter(|x| !x.is_empty()),
                difficulty: v.difficulty.parse().ok(),
                resource: Resource::from_id(&v.resource),
                situation: Situation::from_id(&v.situation),
                mechanic: mechanics.iter().find(|m| m.id == v.mechanic),
                only_pending: v.only_pending,
            };
            filter_combos(content.all_combos(), &f, &learned)
                .into_iter()
                .filter(|c| !v.only_mains || mains.contains(&c.character_id))
                .filter(|c| {
                    q.is_empty()
                        || normalize(&c.combo.name).contains(&q)
                        || normalize(&c.combo.input).contains(&q)
                        || c.combo.modern_input.as_deref().is_some_and(|m| normalize(m).contains(&q))
                        || content.get_character(&c.character_id).is_some_and(|ch| normalize(&ch.name).contains(&q))
                })
                .collect::<Vec<&'static ComboWithCharacter>>()
        })
    });
    let filtering = move || view.with(|v| *v != CombosView::default());
    let reset = move |_| view.set(CombosView::default());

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
                        prop:value=move || view.with(|v| v.query.clone())
                        on:input=move |e| view.update(|v| v.query = event_target_value(&e))
                    />
                </label>
                <label>
                    <span>"Personagem"</span>
                    <select class="fighters" on:change=move |e| view.update(|v| v.character = event_target_value(&e))>
                        <option value="" prop:selected=move || view.with(|v| v.character.is_empty())>"Todos"</option>
                        <CharacterOptions
                            characters=content.characters().iter().collect()
                            selected=Signal::derive(move || view.with(|v| v.character.clone()))
                        />
                    </select>
                </label>
                {filter_list(
                    view,
                    "Dificuldade",
                    "Todas",
                    [1u8, 2, 3].map(|d| (d.to_string(), difficulty_label(d).into())).to_vec(),
                    |v| &v.difficulty,
                    |v, x| v.difficulty = x,
                )}
                {filter_list(
                    view,
                    "Mecânica",
                    "Qualquer",
                    mechanics.iter().map(|m| (m.id.into(), m.label.into())).collect(),
                    |v| &v.mechanic,
                    |v, x| v.mechanic = x,
                )}
                {filter_list(
                    view,
                    "Recurso",
                    "Qualquer",
                    game.resources.iter().map(|&r| (r.id().into(), resource_label(r).into())).collect(),
                    |v| &v.resource,
                    |v, x| v.resource = x,
                )}
                {filter_list(
                    view,
                    "Situação",
                    "Qualquer",
                    game.situations.iter().map(|&x| (x.id().into(), situation_label(x).into())).collect(),
                    |v| &v.situation,
                    |v, x| v.situation = x,
                )}
                <div class="filters__checks">
                    {filter_check(view, "Só os que faltam", |v| v.only_pending, |v, on| v.only_pending = on)}
                    {filter_check(view, "Só meus mains", |v| v.only_mains, |v, on| v.only_mains = on)}
                </div>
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
