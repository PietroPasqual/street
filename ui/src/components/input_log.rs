use leptos::prelude::*;
use sf6_core::input::types::Entry;

use crate::components::input_string::InputString;

const SHOWN: usize = 14;

/// Histórico dos últimos apertos, do mais novo para o mais antigo, com o tempo desde o anterior.
#[component]
pub fn InputLog(entries: RwSignal<Vec<Entry>>) -> impl IntoView {
    let rows = move || {
        entries.with(|all| {
            let presses: Vec<&Entry> = all.iter().filter(|e| !e.press.is_empty()).collect();
            let presses = &presses[presses.len().saturating_sub(SHOWN + 1)..];
            let mut rows: Vec<(Entry, Option<i64>)> = presses
                .iter()
                .enumerate()
                .map(|(i, e)| ((*e).clone(), (i > 0).then(|| (e.t - presses[i - 1].t).round() as i64)))
                .collect();
            let skip = rows.len().saturating_sub(SHOWN);
            rows.drain(..skip);
            rows.reverse();
            rows
        })
    };
    view! {
        <section class="log" aria-labelledby="log-title">
            <h2 id="log-title" class="log__title">"Seus inputs"</h2>
            {move || entries.with(|all| all.iter().all(|e| e.press.is_empty())).then(|| view! {
                <p class="log__empty">"Aperte qualquer botão de ataque para ver aqui."</p>
            })}
            <ol class="log__list" aria-labelledby="log-title">
                {move || {
                    rows()
                        .into_iter()
                        .enumerate()
                        .map(|(i, (e, gap))| {
                            view! {
                                <li class=if i == 0 { "log__row log__row--new" } else { "log__row" }>
                                    <span class="log__input">
                                        {if e.dir == 5 {
                                            view! { <span class="cap cap--dir cap--neutral" aria-label="neutro">"•"</span> }.into_any()
                                        } else {
                                            view! { <InputString input=e.dir.to_string() /> }.into_any()
                                        }}
                                        {e.press.iter().map(|b| view! { <InputString input=b.id() /> }).collect_view()}
                                    </span>
                                    <span class="log__gap">{gap.map(|g| format!("+{g} ms")).unwrap_or_default()}</span>
                                </li>
                            }
                        })
                        .collect_view()
                }}
            </ol>
        </section>
    }
}
