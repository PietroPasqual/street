use leptos::prelude::*;
use sf6_core::history::{Day, Practice, date_label, simulated, timed};
use sf6_core::hud::Mode;
use sf6_core::input::combo::Step;
use sf6_core::session::Tally;

use crate::components::step_accuracy_chart::{fraction, in_words};
use crate::state::today;

/// Dias de treino no gráfico; a tabela mostra todos os guardados.
const SHOWN: usize = 14;

fn day_name(day: i32) -> String {
    if day == today() { "Hoje".to_owned() } else { date_label(day) }
}

/// O último dia de treino contra os anteriores, numa frase.
fn summary(trained: &[Day]) -> String {
    let Some((last, before)) = trained.split_last() else {
        return "Faça a primeira tentativa: os acertos de cada dia ficam guardados aqui.".to_owned();
    };
    let rate = |t: Tally| t.rate().unwrap_or(0);
    let mut text = format!("{}: {} ({}%).", day_name(last.day), in_words(last.train), rate(last.train));
    let earlier = before
        .iter()
        .fold(Tally::default(), |a, d| Tally { attempts: a.attempts + d.train.attempts, hits: a.hits + d.train.hits });
    match before.len() {
        0 => {}
        1 => text.push_str(&format!(" No dia de treino anterior, {}%.", rate(earlier))),
        n => text.push_str(&format!(" Nos {n} dias de treino anteriores, {}%.", rate(earlier))),
    }
    text
}

/// Uma coluna por dia de treino, da mais antiga para a mais nova.
fn columns(trained: &[Day]) -> impl IntoView + use<> {
    let first = trained.len().saturating_sub(SHOWN);
    trained[first..]
        .iter()
        .map(|d| {
            let rate = d.train.rate().unwrap_or(0);
            let words = format!("{}: {}, melhor série {}", day_name(d.day), in_words(d.train), d.best);
            view! {
                <li class="days__item" data-tip=words>
                    <span class="sr">{words.clone()}</span>
                    <span class="days__plot" aria-hidden="true" style=format!("--v: {rate};")>
                        <span class="days__value">{format!("{rate}%")}</span>
                        <span class="days__bar"></span>
                    </span>
                    <span class="days__date" aria-hidden="true">{day_name(d.day)}</span>
                </li>
            }
        })
        .collect_view()
}

fn table(days: &[Day]) -> impl IntoView + use<> {
    let rows = days
        .iter()
        .rev()
        .map(|d| {
            let best = if d.train.attempts == 0 { "–".to_owned() } else { d.best.to_string() };
            view! {
                <tr>
                    <th scope="row">{day_name(d.day)}</th>
                    <td>{fraction(d.train)}</td>
                    <td>{fraction(d.fight)}</td>
                    <td>{best}</td>
                </tr>
            }
        })
        .collect_view();
    view! {
        <details class="session__numbers">
            <summary>"Ver dia a dia"</summary>
            <table class="moves">
                <caption>"Acertos em tentativas, por dia"</caption>
                <thead>
                    <tr>
                        <th scope="col">"Dia"</th>
                        <th scope="col">"Treino"</th>
                        <th scope="col">"Luta"</th>
                        <th scope="col">"Melhor série"</th>
                    </tr>
                </thead>
                <tbody>{rows}</tbody>
            </table>
        </details>
    }
}

/// O que o combo já tem guardado dos outros dias, e de onde sai o aviso de cedo e tarde.
#[component]
pub fn PracticeHistory(
    #[prop(into)] practice: Signal<Practice>,
    #[prop(into)] steps: Signal<Vec<Step>>,
    /// A tecla de "Pegou no jogo".
    #[prop(into)]
    key: Signal<Option<String>>,
    #[prop(into)] on_forget: Callback<()>,
) -> impl IntoView {
    let trained = Memo::new(move |_| {
        practice.with(|p| p.days().iter().copied().filter(|d| d.train.attempts > 0).collect::<Vec<_>>())
    });
    let fight = Memo::new(move |_| practice.with(|p| p.total(Mode::Fight)));
    let has_timed = Memo::new(move |_| steps.with(|s| (0..s.len()).any(|i| timed(s, i))));
    let source = move || {
        let count = steps.with(Vec::len);
        let by_game = steps.with(|st| (0..st.len()).filter(|&i| timed(st, i)).all(|i| simulated(st, i)));
        let taught = practice.with(|p| p.taught(count));
        let how = key.get().map_or_else(String::new, |k| format!(" ({k})"));
        if taught > 0 {
            let what = if taught == 1 { "1 passo vale" } else { "Alguns passos valem" };
            return view! {
                <span>{format!("{what} pelo tempo que você viu pegar no jogo.")}</span>
                <button type="button" class="link" on:click=move |_| on_forget.run(())>"Voltar aos tempos do jogo"</button>
            }
            .into_any();
        }
        match practice.with(|p| p.tempo(count)) {
            Some(t) if t.confirmed => view! {
                <span>"Cedo e tarde são medidos pelo acerto que você confirmou."</span>
                <button type="button" class="link" on:click=move |_| on_forget.run(())>"Voltar ao meu costume"</button>
            }
            .into_any(),
            _ if by_game => format!(
                "Cedo e tarde são conferidos com os tempos de cada golpe no jogo. Se o app reprovar um combo que pegou, aperte Pegou no jogo{how} e aquele tempo passa a valer.",
            )
            .into_any(),
            Some(_) => format!(
                "Cedo e tarde são medidos pelo ritmo dos seus últimos acertos. O app não vê a tela: quando o combo pegar mesmo, aperte Pegou no jogo{how} e aquele tempo vira a referência.",
            )
            .into_any(),
            None => {
                let left = practice.with(|p| p.missing_hits(count));
                let hits = if left == 1 { "Falta 1 acerto".to_owned() } else { format!("Faltam {left} acertos") };
                format!(
                    "{hits} para o app avisar quando um golpe sai cedo ou tarde. Para começar já, aperte Pegou no jogo{how} logo depois de um combo que pegou.",
                )
                .into_any()
            }
        }
    };
    view! {
        <section class="session history" aria-labelledby="historico-titulo">
            <h2 id="historico-titulo">"Histórico deste combo"</h2>
            <p class="session__verdict">{move || trained.with(|d| summary(d))}</p>
            {move || {
                trained.with(|d| (!d.is_empty()).then(|| view! {
                    <ol class="days" aria-label="Acerto por dia de treino">{columns(d)}</ol>
                }))
            }}
            <Show when=move || { fight.get().attempts > 0 }>
                <p class="history__line">{move || format!("Na luta: {}.", in_words(fight.get()))}</p>
            </Show>
            <Show when=move || has_timed.get()>
                <p class="history__line" data-testid="ritmo">{source}</p>
            </Show>
            {move || practice.with(|p| (!p.days().is_empty()).then(|| table(p.days())))}
        </section>
    }
}
