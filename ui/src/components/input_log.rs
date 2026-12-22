use leptos::prelude::*;
use sf6_core::input::log::{direction_trail, frames};
use sf6_core::input::types::Entry;

use crate::components::input_string::InputString;

const SHOWN: usize = 14;

#[derive(Clone, PartialEq)]
struct Row {
    entry: Entry,
    /// Tempo desde o aperto anterior, em ms.
    gap: Option<f64>,
    /// Direções feitas logo antes do aperto (sem a do próprio aperto).
    trail: Vec<u8>,
}

impl Row {
    /// O segundo botão de um PP chega depois do primeiro, no mesmo aperto: a linha é refeita com os dois.
    fn key(&self) -> (u64, usize) {
        (self.entry.t.to_bits(), self.entry.press.len())
    }
}

fn dir_cap(dir: u8) -> AnyView {
    if dir == 5 {
        view! { <span class="cap cap--dir cap--neutral" aria-label="neutro">"•"</span> }.into_any()
    } else {
        view! { <InputString input=dir.to_string() /> }.into_any()
    }
}

/// "+183 ms (11f)": o jogo roda a 60 FPS, então o intervalo em frames é o que importa para links e cancels.
fn gap_text(ms: f64) -> String {
    format!("+{} ms ({}f)", ms.round() as i64, frames(ms))
}

/// Histórico dos últimos apertos, do mais novo para o mais antigo, com o tempo desde o anterior
/// e o rastro de direções que veio antes de cada um (para ver a diagonal que faltou num especial).
/// Cada aperto tem a sua linha (chave = hora do aperto): só a linha nova entra animada.
#[component]
pub fn InputLog(entries: RwSignal<Vec<Entry>>) -> impl IntoView {
    // só muda quando muda a lista de apertos; mexer a direção depois do último aperto não mexe no histórico
    let rows = Memo::new(move |_| {
        entries.with(|all| {
            let presses: Vec<usize> =
                all.iter().enumerate().filter(|(_, e)| !e.press.is_empty()).map(|(i, _)| i).collect();
            let presses = &presses[presses.len().saturating_sub(SHOWN + 1)..];
            let mut rows: Vec<Row> = presses
                .iter()
                .enumerate()
                .map(|(k, &i)| Row {
                    entry: all[i].clone(),
                    gap: (k > 0).then(|| all[i].t - all[presses[k - 1]].t),
                    trail: direction_trail(all, i),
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
                                    {(!row.trail.is_empty())
                                        .then(|| {
                                            view! {
                                                <span class="log__trail" data-testid="trail">
                                                    <span class="sr">"antes:"</span>
                                                    {row.trail.iter().map(|&d| dir_cap(d)).collect_view()}
                                                </span>
                                            }
                                        })}
                                    {dir_cap(e.dir)}
                                    {e.press.iter().map(|b| view! { <InputString input=b.id() /> }).collect_view()}
                                </span>
                                <span class="log__gap">{row.gap.map(gap_text).unwrap_or_default()}</span>
                            </li>
                        }
                    }
                </For>
            </ol>
        </section>
    }
}
