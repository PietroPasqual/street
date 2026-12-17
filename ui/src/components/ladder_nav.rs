use leptos::prelude::*;
use sf6_core::data::Character;
use sf6_core::filters::ladder_neighbors;

/// Um degrau vizinho: id e nome do combo.
type Rung = Option<(String, String)>;

/// Setas ← Anterior / Próximo → que andam pela escada do lutador sem abrir a lista de combos.
/// Nas pontas da escada a seta correspondente fica desligada.
#[component]
pub fn LadderNav(
    #[prop(into)] character: Signal<&'static Character>,
    #[prop(into)] combo_id: Signal<String>,
    #[prop(into)] on_pick: Callback<String>,
) -> impl IntoView {
    let rung = |c: Option<&sf6_core::data::Combo>| -> Rung { c.map(|c| (c.id.clone(), c.name.clone())) };
    let neighbors = Memo::new(move |_| {
        let (prev, next) = ladder_neighbors(&character.get().combos, &combo_id.get());
        (rung(prev), rung(next))
    });
    let prev = move || neighbors.with(|n| n.0.clone());
    let next = move || neighbors.with(|n| n.1.clone());
    let go = move |r: Rung| {
        if let Some((id, _)) = r {
            on_pick.run(id);
        }
    };
    let title = |r: Rung| r.map(|(_, name)| name).unwrap_or_default();

    view! {
        <div class="ladder" role="group" aria-label="Escada do lutador">
            <button
                type="button"
                class="btn btn--secondary btn--small"
                disabled=move || prev().is_none()
                title=move || title(prev())
                on:click=move |_| go(prev())
            >
                <span aria-hidden="true">"← "</span>
                "Anterior"
            </button>
            <button
                type="button"
                class="btn btn--secondary btn--small"
                disabled=move || next().is_none()
                title=move || title(next())
                on:click=move |_| go(next())
            >
                "Próximo"
                <span aria-hidden="true">" →"</span>
            </button>
        </div>
    }
}
