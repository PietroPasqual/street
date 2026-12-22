use leptos::prelude::*;
use sf6_core::input::combo::Step;
use sf6_core::session::{Session, Side, Tally};

use crate::components::input_string::InputString;
use crate::components::versus_bar::GOAL;

/// Cor da taxa de acerto. O número ao lado sempre diz o valor.
fn tone(rate: u32) -> &'static str {
    match rate {
        80.. => "good",
        50.. => "warn",
        _ => "bad",
    }
}

fn percent(t: Tally) -> String {
    t.rate().map_or_else(|| "–".to_owned(), |r| format!("{r}%"))
}

fn fraction(t: Tally) -> String {
    if t.attempts == 0 { "–".to_owned() } else { format!("{}/{} ({})", t.hits, t.attempts, percent(t)) }
}

/// "7 acertos em 10 tentativas".
fn in_words(t: Tally) -> String {
    let hits = if t.hits == 1 { "acerto" } else { "acertos" };
    let attempts = if t.attempts == 1 { "tentativa" } else { "tentativas" };
    format!("{} {hits} em {} {attempts}", t.hits, t.attempts)
}

fn side_class(base: &str, side: Side) -> String {
    format!("{base} {base}--{}", side.label().to_lowercase())
}

/// Barra de 0 a 100 com a base reta e a ponta arredondada; o CSS dá o comprimento e a cor.
#[component]
fn Bar(#[prop(into)] value: Signal<u32>, #[prop(into)] color: Signal<String>) -> impl IntoView {
    view! {
        <svg
            class=move || format!("bar bar--{}", color.get())
            style=move || format!("--v: {};", value.get().min(100))
            aria-hidden="true"
        >
            <rect class="bar__track" width="100%" height="100%" />
            <rect class="bar__fill" height="100%" />
        </svg>
    }
}

/// Uma medida dos dois lados da tela, com as barras saindo do meio para fora.
#[component]
fn MirrorRow(
    session: Signal<Session>,
    title: &'static str,
    /// Tamanho da barra (0 a 100), o número escrito e a explicação por extenso.
    measure: fn(&Session, Side) -> (u32, String, String),
) -> impl IntoView {
    let half = move |side: Side| {
        let m = Memo::new(move |_| session.with(|s| measure(s, side)));
        view! {
            <div class=side_class("mirror__half", side) title=move || m.get().2>
                <Bar value=Signal::derive(move || m.get().0) color=side.label().to_lowercase() />
                <span class="sr">{format!("{title} no lado {}: ", side.label())}</span>
                <span class="mirror__value">{move || m.get().1}</span>
            </div>
        }
    };
    view! {
        <div class="mirror__row">
            {half(Side::P1)}
            <span class="mirror__what" aria-hidden="true">{title}</span>
            {half(Side::P2)}
        </div>
    }
}

fn hit_rate(session: &Session, side: Side) -> (u32, String, String) {
    let t = session.side(side).tally;
    (t.rate().unwrap_or(0), percent(t), format!("Lado {}: {}", side.label(), in_words(t)))
}

fn best_streak(session: &Session, side: Side) -> (u32, String, String) {
    let best = session.side(side).best;
    let hint = format!("Lado {}: {best} seguidos na melhor série, de {GOAL} para dominar", side.label());
    (best * 100 / GOAL, best.to_string(), hint)
}

/// Um passo do mapa: o comando e, embaixo, quanto ele sai de cada lado em que já foi tentado.
#[component]
fn StepColumn(session: Signal<Session>, index: usize, step: Step) -> impl IntoView {
    let worst = Memo::new(move |_| session.with(Session::bottleneck).filter(|b| b.step == index).map(|b| b.side));
    let gauge = move |side: Side| {
        let tally = Memo::new(move |_| session.with(|s| s.step(index, side)));
        let rate = Signal::derive(move || tally.get().rate().unwrap_or(0));
        view! {
            <Show when=move || { tally.get().attempts > 0 }>
                <p
                    class="gauge"
                    class:gauge--worst=move || worst.get() == Some(side)
                    title=move || format!("Lado {}: {}", side.label(), in_words(tally.get()))
                >
                    <span class="gauge__side">{side.label()}</span>
                    <Bar value=rate color=Signal::derive(move || tone(rate.get()).to_owned()) />
                    <span class="gauge__value">{move || percent(tally.get())}</span>
                </p>
            </Show>
        }
    };
    let untried = move || session.with(|s| Side::BOTH.iter().all(|&side| s.step(index, side).attempts == 0));
    let gauges = if step.verifiable {
        view! {
            {gauge(Side::P1)}
            {gauge(Side::P2)}
            <Show when=untried>
                <p class="gauge__none">"ainda não tentado"</p>
            </Show>
        }
        .into_any()
    } else {
        view! { <p class="gauge__none">"não conferido"</p> }.into_any()
    };
    view! {
        <li
            class="stepmap__item"
            class:stepmap__item--unread=!step.verifiable
            class:stepmap__item--worst=move || worst.get().is_some()
        >
            <p class="stepmap__head">
                <span class="stepmap__n">{index + 1}</span>
                <InputString input=step.label />
            </p>
            {gauges}
            <Show when=move || worst.get().is_some()>
                <p class="stepmap__tag">"Gargalo"</p>
            </Show>
        </li>
    }
}

/// O que a sessão já permite dizer, numa frase.
fn verdict(session: &Session, steps: &[Step]) -> AnyView {
    if session.total().attempts == 0 {
        return "Faça a primeira tentativa para ver onde o combo quebra.".into_any();
    }
    if let Some(b) = session.bottleneck()
        && let Some(step) = steps.get(b.step)
    {
        return view! {
            <strong>{format!("Passo {}", b.step + 1)}</strong>
            <InputString input=step.label.clone() />
            <span>{format!("{}% de acerto no lado {}. É onde o combo mais quebra.", b.rate, b.side.label())}</span>
        }
        .into_any();
    }
    match session.missing() {
        0 => "Nenhum passo quebrou nesta sessão.".into_any(),
        1 => "Mais uma tentativa e dá para apontar o passo que mais quebra.".into_any(),
        n => format!("Mais {n} tentativas e dá para apontar o passo que mais quebra.").into_any(),
    }
}

/// Os mesmos números do gráfico, em tabela.
#[component]
fn Numbers(session: Signal<Session>, steps: Signal<Vec<Step>>) -> impl IntoView {
    // sem passo, a linha é a do combo inteiro
    let cells = move |step: Option<usize>| {
        let of = |s: &Session, side| step.map_or_else(|| s.side(side).tally, |i| s.step(i, side));
        let [p1, p2] = session.with(|s| Side::BOTH.map(|side| fraction(of(s, side))));
        view! {
            <td>{p1}</td>
            <td>{p2}</td>
        }
    };
    let rows = move || {
        steps
            .get()
            .into_iter()
            .enumerate()
            .filter(|(_, step)| step.verifiable)
            .map(|(i, step)| {
                view! {
                    <tr>
                        <th scope="row">{format!("{}. ", i + 1)} <InputString input=step.label /></th>
                        {cells(Some(i))}
                    </tr>
                }
            })
            .collect_view()
    };
    view! {
        <table class="moves">
            <caption>"Acertos em tentativas, por passo e por lado da tela"</caption>
            <thead>
                <tr>
                    <th scope="col">"Passo"</th>
                    <th scope="col">"Lado P1"</th>
                    <th scope="col">"Lado P2"</th>
                </tr>
            </thead>
            <tbody>
                {rows}
                <tr>
                    <th scope="row">"Combo inteiro"</th>
                    {move || cells(None)}
                </tr>
            </tbody>
        </table>
    }
}

/// Resumo da sessão: os dois lados da tela frente a frente e, passo a passo, onde o combo quebra.
#[component]
pub fn StepAccuracyChart(
    #[prop(into)] session: Signal<Session>,
    #[prop(into)] steps: Signal<Vec<Step>>,
) -> impl IntoView {
    let started = Memo::new(move |_| session.with(|s| s.total().attempts > 0));
    view! {
        <section class="session" aria-labelledby="resumo-titulo">
            <h2 id="resumo-titulo">"Resumo da sessão"</h2>
            <p class="session__verdict">{move || session.with(|s| steps.with(|st| verdict(s, st)))}</p>
            <Show when=move || started.get()>
                <div class="mirror">
                    <p class="mirror__sides" aria-hidden="true">
                        <span class="mirror__key mirror__key--p1">"Lado P1"</span>
                        <span class="mirror__key mirror__key--p2">"Lado P2"</span>
                    </p>
                    <MirrorRow session=session title="Taxa de acerto" measure=hit_rate />
                    <MirrorRow session=session title="Melhor série" measure=best_streak />
                </div>
                <ol class="stepmap" aria-label="Acerto por passo">
                    {move || {
                        steps
                            .get()
                            .into_iter()
                            .enumerate()
                            .map(|(index, step)| view! { <StepColumn session=session index=index step=step /> })
                            .collect_view()
                    }}
                </ol>
                <details class="session__numbers">
                    <summary>"Ver números"</summary>
                    <Numbers session=session steps=steps />
                </details>
            </Show>
        </section>
    }
}
