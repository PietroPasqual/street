use leptos::prelude::*;
use sf6_core::data::content_for;
use sf6_core::games::GAMES;

use crate::components::art::Portrait;
use crate::state::use_app;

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
                        let style = format!("--accent: {};", g.color);
                        if g.available {
                            let roster = content_for(g.id).characters().len();
                            let text = if g.reads_inputs {
                                format!("{roster} lutadores, combos e treino")
                            } else {
                                format!("{roster} lutadores e combos")
                            };
                            view! {
                                <li>
                                    <button type="button" class="game" style=style on:click=move |_| s.choose_game(g)>
                                        <span class="game__art">
                                            <Portrait id=g.cover.to_owned() class="game__portrait" game=g.id />
                                            <span class="game__name">{g.name}</span>
                                        </span>
                                        <span class="game__text">{text}</span>
                                    </button>
                                </li>
                            }
                                .into_any()
                        } else {
                            view! {
                                <li class="game game--soon" style=style>
                                    <span class="game__art">
                                        <span class="game__name">{g.name}</span>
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
