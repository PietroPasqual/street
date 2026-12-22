use leptos::html::H1;
use leptos::prelude::*;
use sf6_core::quiz::{Level, QUESTIONS, level_from_answers};

use crate::components::rolling_number::RollingNumber;
use crate::state::{PageId, use_app};

fn blurb(level: Level) -> &'static str {
    match level {
        Level::Iniciante => "O início vai sugerir lutadores fáceis de pegar.",
        Level::Intermediario => "O início vai sugerir lutadores de dificuldade média.",
        Level::Avancado => "O início vai sugerir os lutadores mais exigentes.",
    }
}

/// Quiz de nível: uma pergunta por vez; no fim, o nível e o "Começar". "Pular" não mexe no nível salvo.
#[component]
pub fn Quiz() -> impl IntoView {
    let s = use_app();
    let answers = RwSignal::new(Vec::<u8>::new());
    let step = move || answers.with(Vec::len);
    let done = move || step() >= QUESTIONS.len();
    let level = move || answers.with(|a| level_from_answers(a));
    let points = Memo::new(move |_| answers.with(|a| a.iter().copied().map(u32::from).sum::<u32>()));
    // cada resposta vale o lugar dela na lista, então a última de cada pergunta é a que vale mais
    let most: usize = QUESTIONS.iter().map(|q| q.answers.len() - 1).sum();
    let title = NodeRef::<H1>::new();

    let answer = move |points: u8| {
        answers.update(|a| a.push(points));
        // a pergunta nova fica no mesmo título: o foco vai para ele, e o leitor de tela lê a próxima
        if let Some(h) = title.get_untracked() {
            let _ = h.focus();
        }
    };

    let back = move |_| {
        answers.update(|a| {
            a.pop();
        });
        if let Some(h) = title.get_untracked() {
            let _ = h.focus();
        }
    };

    let pips = (0..QUESTIONS.len())
        .map(|i| view! { <span class="quiz__pip" class:quiz__pip--on=move || i <= step()></span> })
        .collect_view();

    view! {
        <div class="page quiz">
            <div class="quiz__top">
                <p class="quiz__step">
                    {move || {
                        if done() { "Pronto".to_owned() } else { format!("Pergunta {} de {}", step() + 1, QUESTIONS.len()) }
                    }}
                </p>
                <p class="quiz__score" data-testid="pontos">
                    <RollingNumber value=points />
                    {format!(" de {most} pontos")}
                </p>
            </div>
            <div class="quiz__pips" aria-hidden="true">
                {pips}
            </div>
            <h1 class="quiz__title" node_ref=title tabindex="-1">
                {move || {
                    if done() { format!("Seu nível: {}", level().label()) } else { QUESTIONS[step()].text.to_owned() }
                }}
            </h1>
            {move || {
                if done() {
                    view! {
                        <p class="quiz__lede">{blurb(level())}" Todos os lutadores continuam abertos."</p>
                        <div class="quiz__actions">
                            <button
                                type="button"
                                class="btn btn--primary"
                                on:click=move |_| {
                                    s.set_level(level());
                                    s.go(PageId::Inicio, None);
                                }
                            >
                                "Começar"
                            </button>
                            <button type="button" class="link" on:click=back>
                                "Voltar"
                            </button>
                        </div>
                    }
                        .into_any()
                } else {
                    let options = QUESTIONS[step()]
                        .answers
                        .iter()
                        .zip(0u8..)
                        .map(|(text, points)| {
                            view! {
                                <li>
                                    <button type="button" class="btn quiz__answer" on:click=move |_| answer(points)>
                                        {*text}
                                    </button>
                                </li>
                            }
                        })
                        .collect_view();
                    view! {
                        <ul class="quiz__answers">{options}</ul>
                        <div class="quiz__actions">
                            {(step() > 0).then(|| view! {
                                <button type="button" class="link" on:click=back>"Voltar"</button>
                            })}
                            <button
                                type="button"
                                class="link quiz__skip"
                                on:click=move |_| {
                                    s.skip_quiz();
                                    s.go(PageId::Inicio, None);
                                }
                            >
                                "Pular"
                            </button>
                        </div>
                    }
                        .into_any()
                }
            }}
        </div>
    }
}
