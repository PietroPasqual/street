use leptos::prelude::*;
use sf6_core::data::Combo;
use sf6_core::filters::ladder_neighbors;

use crate::components::input_string::arrow;

/// Um degrau vizinho: id e nome do combo.
type Rung = Option<(String, String)>;

/// Setas ← Anterior / Próximo → que andam pela escada do lutador sem abrir a lista de combos.
/// Nas pontas da escada a seta correspondente fica desligada.
#[component]
pub fn LadderNav(
    #[prop(into)] ladder: Signal<Vec<&'static Combo>>,
    #[prop(into)] combo_id: Signal<String>,
    #[prop(into)] on_pick: Callback<String>,
) -> impl IntoView {
    let rung = |c: Option<&Combo>| -> Rung { c.map(|c| (c.id.clone(), c.name.clone())) };
    let neighbors = Memo::new(move |_| {
        let (prev, next) = ladder.with(|l| ladder_neighbors(l, &combo_id.get()));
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
                data-tip=move || title(prev())
                on:click=move |_| go(prev())
            >
                {arrow(180)}
                "Anterior"
            </button>
            <button
                type="button"
                class="btn btn--secondary btn--small"
                disabled=move || next().is_none()
                data-tip=move || title(next())
                on:click=move |_| go(next())
            >
                "Próximo"
                {arrow(0)}
            </button>
        </div>
    }
}
