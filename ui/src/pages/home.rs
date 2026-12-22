use leptos::html::Dialog;
use leptos::prelude::*;
use sf6_core::data::{Character, Upcoming};
use sf6_core::filters::featured_in;

use crate::components::art::Portrait;
use crate::components::icon::{Icon, IconName};
use crate::components::input_string::InputString;
use crate::state::{PageId, today, use_app};

/// Os quatro apertos do Hadoken, acesos um por um como no jogo.
const SEQUENCE: [&str; 4] = ["2", "3", "6", "P"];

/// Quantos lutadores aparecem na fileira de destaques.
const FEATURED: usize = 4;

/// Quantas novidades do jogo cabem no Início; o resto fica na janela "Ver novidades".
const NEWS_ON_HOME: usize = 2;

/// Combos parados que cabem em "Para revisar".
const REVIEW: usize = 3;

fn combos_label(n: usize) -> String {
    if n == 1 { "1 combo para treinar".to_owned() } else { format!("{n} combos para treinar") }
}

/// Cartão de lutador da fileira do Início: arte, estilo e uma linha de texto; leva à página dele.
fn feature_card(c: &'static Character, text: String) -> impl IntoView {
    let s = use_app();
    let id = c.id.clone();
    view! {
        <li>
            <button
                type="button"
                class="feature"
                style=format!("--fighter: {};", c.color)
                on:click=move |_| s.go(PageId::Personagem, Some(id.clone()))
            >
                <span class="feature__art">
                    <Portrait id=c.id.clone() class="feature__portrait" />
                    <span class="feature__mark">{c.name.clone()}</span>
                </span>
                <span class="feature__name">{c.archetype.clone()}</span>
                <span class="feature__text">{text}</span>
            </button>
        </li>
    }
}

/// Janela com todas as novidades anunciadas do jogo e o aviso de que patches mudam combos.
#[component]
fn UpcomingDialog(title: String, upcoming: &'static Upcoming) -> impl IntoView {
    let dialog = NodeRef::<Dialog>::new();
    let open = move |_| {
        if let Some(d) = dialog.get_untracked() {
            let _ = d.show_modal();
        }
    };
    let close = move |_| {
        if let Some(d) = dialog.get_untracked() {
            d.close();
        }
    };
    let items = upcoming
        .items
        .iter()
        .map(|u| {
            view! {
                <li class="upcoming__item">
                    <span class="upcoming__when">{u.when.clone()}</span>
                    <strong class="upcoming__title">{u.title.clone()}</strong>
                    <span class="upcoming__text">{u.text.clone()}</span>
                </li>
            }
        })
        .collect_view();
    view! {
        <button type="button" class="link news__more" on:click=open>
            "Ver novidades e o que muda nos combos"
        </button>
        <dialog node_ref=dialog class="backup upcoming" aria-labelledby="upcoming-dialog-title">
            <h2 id="upcoming-dialog-title">{title.clone()}</h2>
            <p class="backup__lede">{format!("Anúncios oficiais conferidos em {}.", upcoming.checked)}</p>
            <ul class="upcoming__list" aria-label=title>{items}</ul>
            <p class="upcoming__note">
                <strong>"Os combos podem mudar. "</strong>
                {upcoming.note.clone()}
            </p>
            <button type="button" class="btn backup__close" on:click=close>
                "Fechar"
            </button>
        </dialog>
    }
}

#[component]
pub fn Home() -> impl IntoView {
    let s = use_app();
    let content = s.content();
    let total = content.all_combos().len();
    // conta só ids que ainda existem (um combo renomeado não infla o número)
    let done = move || content.all_combos().iter().filter(|c| s.is_learned(&c.combo.id)).count();
    let last =
        Memo::new(move |_| s.progress.with(|p| p.last_character.as_deref().and_then(|id| content.get_character(id))));
    let steps = SEQUENCE
        .iter()
        .enumerate()
        .map(|(i, step)| {
            view! {
                <span class="hero__step" style=format!("--i: {i};")>
                    <InputString input=*step large=true />
                </span>
            }
        })
        .collect_view();

    // o destaque ganha a cor do último lutador aberto; sem histórico, a do jogo
    let fighter = move || last.get().map_or_else(|| "var(--accent)".to_owned(), |c| c.color.clone());
    let art = move || match last.get() {
        // nome gigante atrás e o lutador na frente, como na tela de seleção
        Some(c) => view! {
            <span class="hero__monogram">{c.name.clone()}</span>
            <Portrait id=c.id.clone() class="hero__portrait" />
        }
        .into_any(),
        None => ().into_any(),
    };

    let cta = move || match last.get() {
        Some(c) => {
            let id = c.id.clone();
            view! {
                <button
                    type="button"
                    class="btn btn--primary continue"
                    on:click=move |_| s.go(PageId::Personagem, Some(id.clone()))
                >
                    {format!("Continuar com {}", c.name)}
                </button>
            }
            .into_any()
        }
        None => view! {
            <button
                type="button"
                class="btn btn--primary continue"
                on:click=move |_| s.go(PageId::Personagens, None)
            >
                "Escolher meu lutador"
            </button>
        }
        .into_any(),
    };

    // com nível do quiz, a fileira mostra lutadores da dificuldade dele; sem nível, os fáceis
    let level = s.progress.with_untracked(|p| p.level);
    let featured_title = if level.is_some() { "Para o seu nível" } else { "Bons para começar" };
    let picks = featured_in(content, level.map_or(1, |l| l.difficulty()), FEATURED)
        .into_iter()
        .map(|c| feature_card(c, combos_label(c.combos.len())))
        .collect_view();

    // acesso direto aos mains, com quanto da escada de cada um já foi
    let mains = s.mains();
    let mains_block = (!mains.is_empty()).then(|| {
        let cards = mains
            .into_iter()
            .map(|c| {
                let learned = c.combos.iter().filter(|x| s.is_learned(&x.id)).count();
                feature_card(c, format!("{learned}/{} combos aprendidos", c.combos.len()))
            })
            .collect_view();
        view! {
            <section class="block" aria-labelledby="mains-title">
                <h2 id="mains-title">"Seus mains"</h2>
                <ul class="features" aria-label="Seus mains">{cards}</ul>
            </section>
        }
    });

    // combos treinados que ficaram parados: um toque abre o Treino neles
    let stale: Vec<_> = s
        .history
        .with_untracked(|h| h.stale(today()))
        .into_iter()
        .filter_map(|x| {
            let row = content.all_combos().iter().find(|c| c.combo.id == x.combo_id)?;
            Some((x, row, content.get_character(&row.character_id)?))
        })
        .take(REVIEW)
        .collect();
    let review_block = (!stale.is_empty()).then(|| {
        let items = stale
            .into_iter()
            .map(|(x, row, fighter)| {
                let rate = x.tally.rate().unwrap_or(0);
                view! {
                    <li>
                        <button
                            type="button"
                            class="revisit__item"
                            on:click=move |_| s.go(PageId::Treino, Some(x.combo_id.clone()))
                        >
                            <span class="revisit__name">{row.combo.name.clone()}</span>
                            <span class="revisit__text">
                                {format!("{}, parado há {} dias. {rate}% de acerto até aqui.", fighter.name, x.days)}
                            </span>
                        </button>
                    </li>
                }
            })
            .collect_view();
        view! {
            <section class="block" aria-labelledby="revisit-title">
                <h2 id="revisit-title">"Para revisar"</h2>
                <ul class="revisit" aria-label="Para revisar">{items}</ul>
            </section>
        }
    });

    // o que o jogo já anunciou: lutadores, temporadas e patches que podem mexer nos combos
    let upcoming = content.upcoming();
    let upcoming_title = format!("Próximas atualizações do {}", s.current_game().name);
    let headlines = upcoming
        .items
        .iter()
        .take(NEWS_ON_HOME)
        .map(|u| {
            view! {
                <li class="news__item">
                    <span class="news__when">{u.when.clone()}</span>
                    <strong class="news__title">{u.title.clone()}</strong>
                </li>
            }
        })
        .collect_view();

    view! {
        <div class="page home">
            <div class="home__top">
                <section
                    class="hero"
                    class:hero--fighter=move || last.get().is_some()
                    aria-labelledby="hero-title"
                    style=move || format!("--fighter: {};", fighter())
                >
                    <div class="hero__art" aria-hidden="true">
                        {art}
                        <div class="hero__seq" class:hero__seq--quiet=move || last.get().is_some()>
                            {steps}
                        </div>
                    </div>
                    <div class="hero__body">
                        <p class="hero__kicker">
                            {move || match last.get() {
                                Some(c) => format!("Você parou em {}", c.name),
                                None => "Comece por aqui".to_owned(),
                            }}
                        </p>
                        <h1 id="hero-title" class="hero__title">"Treine o que importa."</h1>
                        <p class="hero__lede">
                            "Ajuste seu controle, entenda cada personagem e pratique combos testados pela comunidade. Tudo offline."
                        </p>
                        <div class="hero__foot">
                            <div class="progress">
                                <p class="progress__count">
                                    <strong>{done}</strong>" de "{total}" combos aprendidos"
                                </p>
                                <div
                                    class="meter"
                                    role="progressbar"
                                    aria-label="Combos aprendidos"
                                    aria-valuemin="0"
                                    aria-valuemax=total.to_string()
                                    aria-valuenow=move || done().to_string()
                                >
                                    <span
                                        class="meter__fill"
                                        style=move || {
                                            let pct = if total > 0 { done() as f64 / total as f64 * 100.0 } else { 0.0 };
                                            format!("width: {pct}%;")
                                        }
                                    ></span>
                                </div>
                            </div>
                            {cta}
                        </div>
                    </div>
                </section>

                <section class="start" aria-labelledby="start-title">
                    <h2 id="start-title" class="start__title">"Comece algo novo"</h2>
                    <div class="paths">
                        <button type="button" class="path" on:click=move |_| s.go(PageId::Controles, None)>
                            <span class="path__icon path__icon--controls" aria-hidden="true">
                                <Icon name=IconName::Pad />
                            </span>
                            <span class="path__title">"Configurar meu controle"</span>
                            <span class="path__text">"Teclado, controle ou hitbox"</span>
                        </button>
                        <button type="button" class="path" on:click=move |_| s.go(PageId::Personagens, None)>
                            <span class="path__icon path__icon--roster" aria-hidden="true">
                                <Icon name=IconName::Fighter />
                            </span>
                            <span class="path__title">"Escolher personagem"</span>
                            <span class="path__text">{format!("{} lutadores com plano de jogo", content.characters().len())}</span>
                        </button>
                        <button type="button" class="path" on:click=move |_| s.go(PageId::Combos, None)>
                            <span class="path__icon path__icon--combos" aria-hidden="true">
                                <Icon name=IconName::Combos />
                            </span>
                            <span class="path__title">"Treinar combos"</span>
                            <span class="path__text">{format!("{total} combos, dos fáceis aos que gastam barra")}</span>
                        </button>
                    </div>
                    <div class="news">
                        <h2 id="upcoming-title" class="start__title">{upcoming_title.clone()}</h2>
                        <ul class="news__list" aria-label=upcoming_title.clone()>{headlines}</ul>
                        <UpcomingDialog title=upcoming_title upcoming=upcoming />
                    </div>
                </section>
            </div>

            {review_block}

            {mains_block}

            <section class="block" aria-labelledby="featured-title">
                <h2 id="featured-title">{featured_title}</h2>
                <ul class="features" aria-label=featured_title>{picks}</ul>
            </section>

        </div>
    }
}
