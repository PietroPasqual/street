use leptos::html::Ol;
use leptos::prelude::*;
use sf6_core::input::combo::Step;
use sf6_core::input::judge::StepStatus;

use crate::components::icon::Tick;
use crate::components::input_string::InputString;

/// Passos em volta do da vez: o anterior, ele e os dois seguintes.
const BEFORE: usize = 1;
const AFTER: usize = 2;

/// Os passos em uma linha. O que não cabe inteiro some e vira "…": nada fica cortado no meio.
#[component]
pub fn HudSteps(
    #[prop(into)] steps: Signal<Vec<Step>>,
    /// Certo, errado ou em aberto, por passo.
    #[prop(into)]
    status: Signal<Vec<StepStatus>>,
    /// O passo da vez; sem ele, todos têm o mesmo peso.
    #[prop(into)]
    focus: Signal<Option<usize>>,
) -> impl IntoView {
    let list = NodeRef::<Ol>::new();
    let more = RwSignal::new(false);
    let seen = move |i: usize, count: usize| match focus.get() {
        // perto do fim, a linha continua cheia: mostra os últimos
        Some(f) => {
            let first = f.saturating_sub(BEFORE).min(count.saturating_sub(BEFORE + 1 + AFTER));
            (first..=first + BEFORE + AFTER).contains(&i)
        }
        None => true,
    };
    // mede depois do desenho: um passo que foi para a segunda linha não aparece
    Effect::new(move |_| {
        let count = steps.with(Vec::len);
        let last_seen = (0..count).rev().find(|&i| seen(i, count));
        request_animation_frame(move || {
            let Some(Some(el)) = list.try_get_untracked() else { return };
            let items = el.children();
            let top = items.item(0).and_then(|_| {
                (0..items.length()).filter_map(|i| items.item(i)).find_map(|x| {
                    let r = x.get_bounding_client_rect();
                    (r.height() > 0.0).then(|| r.top())
                })
            });
            let wrapped = (0..items.length())
                .filter_map(|i| items.item(i))
                .map(|x| x.get_bounding_client_rect())
                .any(|r| r.height() > 0.0 && top.is_some_and(|t| r.top() > t + r.height() / 2.0));
            let _ = more.try_set(wrapped || last_seen.is_some_and(|i| i + 1 < count));
        });
    });
    view! {
        <ol class="hud__steps" aria-label="Passos do combo" node_ref=list>
            {move || {
                let all = steps.get();
                let count = all.len();
                all.into_iter()
                    .enumerate()
                    .map(|(i, step)| {
                        let st = move || status.with(|s| s.get(i).copied().unwrap_or(StepStatus::Pending));
                        let unread = !step.verifiable;
                        view! {
                            <li
                                class=move || {
                                    // com o combo certo inteiro, não há passo da vez
                                    let turn = focus.get() == Some(i) && st() != StepStatus::Ok;
                                    let state = if turn { " hudstep--focus" } else { "" };
                                    format!("hudstep hudstep--{}{state}", st().id())
                                }
                                class:hudstep--unread=unread
                                class:hudstep--out=move || !seen(i, count)
                                data-status=move || st().id()
                            >
                                {move || (st() == StepStatus::Ok).then(|| view! { <Tick /> })}
                                <InputString input=step.label.clone() />
                            </li>
                        }
                    })
                    .collect_view()
            }}
        </ol>
        <span class="hud__more" class:hud__more--on=move || more.get() title="O combo continua">"…"</span>
    }
}
