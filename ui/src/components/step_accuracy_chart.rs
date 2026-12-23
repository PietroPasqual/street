use leptos::prelude::*;
use sf6_core::hud::Mode;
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

pub fn fraction(t: Tally) -> String {
    if t.attempts == 0 { "–".to_owned() } else { format!("{}/{} ({})", t.hits, t.attempts, percent(t)) }
}

/// Os dois lados e a conta de quem não tem lado: na luta, um combo sem direção é igual dos dois.
const EVERY: [Option<Side>; 3] = [Some(Side::P1), Some(Side::P2), None];

/// "7 acertos em 10 tentativas".
pub fn in_words(t: Tally) -> String {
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
            <div class=side_class("mirror__half", side) data-tip=move || m.get().2>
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
fn StepColumn(session: Signal<Session>, index: usize, step: Step, offset: Signal<usize>) -> impl IntoView {
    let worst = Memo::new(move |_| session.with(Session::bottleneck).filter(|b| b.step == index).map(|b| b.side));
    let gauge = move |side: Option<Side>| {
        let name = side.map_or("–", Side::label);
        let tally = Memo::new(move |_| session.with(|s| s.step(index, side)));
        let rate = Signal::derive(move || tally.get().rate().unwrap_or(0));
        view! {
            <Show when=move || { tally.get().attempts > 0 }>
                <p
                    class="gauge"
                    class:gauge--worst=move || worst.get() == Some(side)
                    data-tip=move || {
                        let what = side.map_or_else(|| "Sem lado definido".to_owned(), |s| format!("Lado {}", s.label()));
                        format!("{what}: {}", in_words(tally.get()))
                    }
                >
                    <span class="gauge__side">{name}</span>
                    <Bar value=rate color=Signal::derive(move || tone(rate.get()).to_owned()) />
                    <span class="gauge__value">{move || percent(tally.get())}</span>
                </p>
            </Show>
        }
    };
    let untried = move || session.with(|s| EVERY.iter().all(|&side| s.step(index, side).attempts == 0));
    let gauges = if step.verifiable {
        view! {
            {EVERY.map(gauge).collect_view()}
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
                <span class="stepmap__n">{move || index + 1 + offset.get()}</span>
                <InputString input=step.label />
            </p>
            {gauges}
            <Show when=move || worst.get().is_some()>
                <p class="stepmap__tag">"Gargalo"</p>
            </Show>
        </li>
    }
}

/// Como treinar só o trecho de um passo.
#[derive(Clone, Copy)]
pub struct Drill {
    pub allowed: Callback<usize, bool>,
    pub start: Callback<usize>,
}

/// O que a sessão já permite dizer, numa frase.
fn verdict(session: &Session, steps: &[Step], offset: usize, drill: Option<Drill>) -> AnyView {
    let drill =
        move |step: usize| {
            drill.filter(|d| d.allowed.run(step)).map(|d| view! {
            <button type="button" class="link" on:click=move |_| d.start.run(step)>"Treinar só este trecho"</button>
        })
        };
    if session.total().attempts == 0 {
        return "Faça a primeira tentativa para ver onde o combo quebra.".into_any();
    }
    if let Some(b) = session.bottleneck()
        && let Some(step) = steps.get(b.step)
    {
        return view! {
            <strong>{format!("Passo {}", b.step + 1 + offset)}</strong>
            <InputString input=step.label.clone() />
            <span>
                {match b.side {
                    Some(side) => format!("{}% de acerto no lado {}. É onde o combo mais quebra.", b.rate, side.label()),
                    None => format!("{}% de acerto. É onde o combo mais quebra.", b.rate),
                }}
            </span>
            {drill(b.step)}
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
fn Numbers(session: Signal<Session>, steps: Signal<Vec<Step>>, offset: Signal<usize>) -> impl IntoView {
    let unsided = Memo::new(move |_| session.with(|s| s.unsided().attempts > 0));
    // sem passo, a linha é a do combo inteiro
    let cells = move |step: Option<usize>| {
        let of = |s: &Session, side: Option<Side>| match (step, side) {
            (Some(i), _) => s.step(i, side),
            (None, Some(side)) => s.side(side).tally,
            (None, None) => s.unsided(),
        };
        let [p1, p2, none] = session.with(|s| EVERY.map(|side| fraction(of(s, side))));
        view! {
            <td>{p1}</td>
            <td>{p2}</td>
            {unsided.get().then(|| view! { <td>{none}</td> })}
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
                        <th scope="row">{format!("{}. ", i + 1 + offset.get())} <InputString input=step.label /></th>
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
                    {move || unsided.get().then(|| view! { <th scope="col">"Sem lado"</th> })}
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
    /// De qual das duas contas são os números.
    mode: Mode,
    /// Quantos passos do combo ficaram antes do primeiro daqui.
    #[prop(into)]
    offset: Signal<usize>,
    #[prop(into)] drill: Signal<Option<Drill>>,
) -> impl IntoView {
    let (id, title) = match mode {
        Mode::Train => ("resumo-titulo", "Resumo da sessão"),
        Mode::Fight => ("resumo-luta", "Resumo da luta"),
    };
    let started = Memo::new(move |_| session.with(|s| s.total().attempts > 0));
    let unsided = Memo::new(move |_| session.with(Session::unsided));
    // combo igual dos dois lados: não há o que comparar
    let sided = Memo::new(move |_| session.with(|s| s.total() != s.unsided()));
    view! {
        <section class="session" aria-labelledby=id>
            <h2 id=id>{title}</h2>
            <p class="session__verdict">{move || session.with(|s| steps.with(|st| verdict(s, st, offset.get(), drill.get())))}</p>
            <Show when=move || started.get()>
                <Show when=move || sided.get()>
                <div class="mirror">
                    <p class="mirror__sides" aria-hidden="true">
                        <span class="mirror__key mirror__key--p1">"Lado P1"</span>
                        <span class="mirror__key mirror__key--p2">"Lado P2"</span>
                    </p>
                    <MirrorRow session=session title="Taxa de acerto" measure=hit_rate />
                    <MirrorRow session=session title="Melhor série" measure=best_streak />
                </div>
                </Show>
                <Show when=move || { unsided.get().attempts > 0 }>
                    <p class="session__unsided">
                        {move || format!("{} em que o lado não muda os comandos.", in_words(unsided.get()))}
                    </p>
                </Show>
                <ol class="stepmap" aria-label="Acerto por passo">
                    {move || {
                        steps
                            .get()
                            .into_iter()
                            .enumerate()
                            .map(|(index, step)| view! { <StepColumn session=session index=index step=step offset=offset /> })
                            .collect_view()
                    }}
                </ol>
                <details class="session__numbers">
                    <summary>"Ver números"</summary>
                    <Numbers session=session steps=steps offset=offset />
                </details>
            </Show>
        </section>
    }
}
