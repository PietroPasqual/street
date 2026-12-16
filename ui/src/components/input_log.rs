use leptos::prelude::*;
use sf6_core::input::types::Entry;

use crate::components::input_string::InputString;

const SHOWN: usize = 14;

#[derive(Clone, PartialEq)]
struct Row {
    entry: Entry,
    gap: Option<i64>,
}

impl Row {
    fn key(&self) -> u64 {
        self.entry.t.to_bits()
    }
}

/// Histórico dos últimos apertos, do mais novo para o mais antigo, com o tempo desde o anterior.
/// Cada aperto tem a sua linha (chave = hora do aperto): só a linha nova entra animada.
#[component]
pub fn InputLog(entries: RwSignal<Vec<Entry>>) -> impl IntoView {
    // só muda quando muda a lista de apertos; mexer a direção sem botão não mexe no histórico
    let rows = Memo::new(move |_| {
        entries.with(|all| {
            let presses: Vec<&Entry> = all.iter().filter(|e| !e.press.is_empty()).collect();
            let presses = &presses[presses.len().saturating_sub(SHOWN + 1)..];
            let mut rows: Vec<Row> = presses
                .iter()
                .enumerate()
                .map(|(i, e)| Row {
                    entry: (*e).clone(),
                    gap: (i > 0).then(|| (e.t - presses[i - 1].t).round() as i64),
                })
                .collect();
            let skip = rows.len().saturating_sub(SHOWN);
            rows.drain(..skip);
            rows.reverse();
            rows
        })
    });
    let newest = Memo::new(move |_| rows.with(|r| r.first().map(Row::key)));
    view! {
        <section class="log" aria-labelledby="log-title">
            <h2 id="log-title" class="log__title">"Seus inputs"</h2>
            {move || {
                rows.with(Vec::is_empty)
                    .then(|| view! { <p class="log__empty">"Aperte qualquer botão de ataque para ver aqui."</p> })
            }}
            <ol class="log__list" aria-labelledby="log-title">
                <For each=move || rows.get() key=Row::key let:row>
                    {
                        let key = row.key();
                        let e = row.entry;
                        view! {
                            <li class=move || {
                                if newest.get() == Some(key) { "log__row log__row--new" } else { "log__row" }
                            }>
                                <span class="log__input">
                                    {if e.dir == 5 {
                                        view! { <span class="cap cap--dir cap--neutral" aria-label="neutro">"•"</span> }
                                            .into_any()
                                    } else {
                                        view! { <InputString input=e.dir.to_string() /> }.into_any()
                                    }}
                                    {e.press.iter().map(|b| view! { <InputString input=b.id() /> }).collect_view()}
                                </span>
                                <span class="log__gap">{row.gap.map(|g| format!("+{g} ms")).unwrap_or_default()}</span>
                            </li>
                        }
                    }
                </For>
            </ol>
        </section>
    }
}
