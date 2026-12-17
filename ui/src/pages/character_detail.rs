use leptos::prelude::*;
use sf6_core::data::{Move, difficulty_label};
use sf6_core::filters::by_difficulty;

use crate::components::art::Portrait;
use crate::components::combo_row::ComboRow;
use crate::components::input_string::InputString;
use crate::state::{PageId, use_app};

fn move_table(moves: &'static [Move], caption: String) -> impl IntoView {
    view! {
        <table class="moves">
            <caption>{caption}</caption>
            <thead>
                <tr>
                    <th scope="col">"Golpe"</th>
                    <th scope="col">"Comando"</th>
                    <th scope="col">"Observação"</th>
                </tr>
            </thead>
            <tbody>
                {moves
                    .iter()
                    .map(|mv| {
                        view! {
                            <tr>
                                <th scope="row">{mv.name.clone()}</th>
                                <td><InputString input=mv.input.clone() /></td>
                                <td>{mv.note.clone().unwrap_or_default()}</td>
                            </tr>
                        }
                    })
                    .collect_view()}
            </tbody>
        </table>
    }
}

fn items(list: &'static [String]) -> impl IntoView {
    list.iter().map(|s| view! { <li>{s.clone()}</li> }).collect_view()
}

#[component]
pub fn CharacterDetail(id: String) -> impl IntoView {
    let s = use_app();
    let back = move |_| s.go(PageId::Personagens, None);
    let game = s.current_game();
    let Some(c) = s.content().get_character(&id) else {
        return view! {
            <div class="page">
                <p class="empty">"Personagem não encontrado."</p>
                <button type="button" class="link" on:click=back>"Voltar ao elenco"</button>
            </div>
        }
        .into_any();
    };
    let combos = if c.combos.is_empty() {
        view! {
            <div class="empty">
                <p>
                    <strong>"Combos em breve."</strong>
                    " Enquanto isso, treine os especiais acima no Training Mode."
                </p>
            </div>
        }
        .into_any()
    } else {
        view! { <ul class="combos">{by_difficulty(&c.combos).into_iter().map(|combo| view! { <ComboRow combo=combo /> }).collect_view()}</ul> }
            .into_any()
    };
    view! {
        <article class="page detail" style=format!("--accent: {};", c.color)>
            <button type="button" class="link back" on:click=back>"Voltar ao elenco"</button>
            <header class="detail__header detail__banner">
                <Portrait id=c.id.clone() class="detail__portrait" />
                <h1 class="detail__name">{c.name.clone()}</h1>
                <p class="detail__facts">
                    <span>{c.archetype.clone()}</span>
                    <span class=format!("diff diff--{}", c.difficulty)>{difficulty_label(c.difficulty)}</span>
                    <span>{c.release.clone()}</span>
                    <span>{format!("Ref.: {}", c.patch)}</span>
                </p>
                <p class="detail__summary">{c.summary.clone()}</p>
                {c.review.unwrap_or(false).then(|| view! {
                    <p class="review review--block">"Parte deste conteúdo ainda não foi conferida. Revise no Training Mode."</p>
                })}
            </header>

            <div class="split">
                <section>
                    <h2>"Pontos fortes"</h2>
                    <ul class="pros">{items(&c.strengths)}</ul>
                </section>
                <section>
                    <h2>"Pontos fracos"</h2>
                    <ul class="cons">{items(&c.weaknesses)}</ul>
                </section>
            </div>

            <section class="block">
                <h2>"Plano de jogo"</h2>
                <ol class="plan">{items(&c.game_plan)}</ol>
            </section>

            <section class="block">
                <h2>"Golpes-chave"</h2>
                {move_table(&c.key_moves, "Os golpes que mais aparecem no jogo dele".into())}
            </section>

            <section class="block">
                <h2>"Golpes especiais"</h2>
                {move_table(&c.specials, format!("Especiais de {}{}", c.name, game.specials_suffix))}
            </section>

            <section class="block">
                <h2>{game.supers_title}</h2>
                {move_table(&c.supers, game.supers_note.into())}
            </section>

            <section class="block">
                <h2>"Combos"</h2>
                {combos}
            </section>
        </article>
    }
    .into_any()
}
