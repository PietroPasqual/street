use leptos::prelude::*;
use sf6_core::data::content_for;
use sf6_core::games::GAMES;

use crate::components::art::Portrait;
use crate::state::use_app;

/// O nome só quebra nos espaços: o hífen de "-Strive-" não fica sozinho no fim da linha.
fn name_words(name: &'static str) -> impl IntoView {
    // o espaço fica fora da palavra: é nele que a linha quebra
    name.split(' ')
        .enumerate()
        .map(|(i, word)| view! { {(i > 0).then_some(" ")} <span class="game__word">{word}</span> })
        .collect_view()
}

/// Primeira tela: qual jogo de luta a pessoa joga. Os jogos sem guia ainda mostram que vêm aí.
#[component]
pub fn Games() -> impl IntoView {
    let s = use_app();

    view! {
        <div class="page gamepick">
            <header class="page__header">
                <p class="gamepick__brand">"Hit Confirm"</p>
                <h1>"Escolha seu jogo"</h1>
                <p class="page__lede">"Guias, combos e treino para o jogo que você joga. Dá para trocar depois."</p>
            </header>
            <ul class="games" aria-label="Jogos">
                {GAMES
                    .iter()
                    .map(|g| {
                        if g.available {
                            let roster = content_for(g.id).characters().len();
                            let text = format!("{roster} lutadores, combos e treino");
                            view! {
                                <li>
                                    <button type="button" class="game" data-game=g.id on:click=move |_| s.choose_game(g)>
                                        <span class="game__art">
                                            <Portrait id=g.cover.to_owned() class="game__portrait" game=g.id />
                                            <span class="game__name">{name_words(g.name)}</span>
                                        </span>
                                        <span class="game__text">{text}</span>
                                    </button>
                                </li>
                            }
                                .into_any()
                        } else {
                            view! {
                                <li class="game game--soon" data-game=g.id>
                                    <span class="game__art">
                                        <span class="game__name">{name_words(g.name)}</span>
                                    </span>
                                    <span class="game__text">"Em breve"</span>
                                </li>
                            }
                                .into_any()
                        }
                    })
                    .collect_view()}
            </ul>
        </div>
    }
}
