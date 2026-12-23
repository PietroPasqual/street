use leptos::prelude::*;
use sf6_core::data::{Combo, Move, difficulty_label};
use sf6_core::filters::by_difficulty;

use crate::components::combo_row::ComboRow;
use crate::components::input_string::InputString;
use crate::components::own_combos::OwnCombosBlock;
use crate::components::sheet_links::SheetLinks;
use crate::components::stage::Stage;
use crate::state::{Drawer, InView, PageId, use_app};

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
                            <tr data-move=mv.name.clone()>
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

/// Um degrau da escada: os combos de uma dificuldade, com quantos já foram aprendidos.
#[component]
fn Rung(step: usize, difficulty: u8, combos: Vec<&'static Combo>) -> impl IntoView {
    let s = use_app();
    let total = combos.len();
    let ids: Vec<String> = combos.iter().map(|c| c.id.clone()).collect();
    let done = Memo::new(move |_| ids.iter().filter(|id| s.is_learned(id)).count());
    let done = move || done.get();
    let title_id = format!("degrau-{step}");
    let labelled_by = title_id.clone();
    let label = format!("Degrau {step} · {}", difficulty_label(difficulty));
    view! {
        <section class="rung" class:rung--done=move || done() == total aria-labelledby=labelled_by>
            <header class="rung__head">
                <h3 class="rung__title" id=title_id>
                    {format!("Degrau {step}")}
                    <span class=format!("diff diff--{difficulty}")>{difficulty_label(difficulty)}</span>
                </h3>
                <span class="rung__count">{move || format!("{}/{total}", done())}</span>
                <span
                    class="rung__meter"
                    role="progressbar"
                    aria-label=format!("{label}: aprendidos")
                    aria-valuemin="0"
                    aria-valuemax=total.to_string()
                    aria-valuenow=move || done().to_string()
                >
                    <span style=move || format!("width: {}%;", done() as f64 / total as f64 * 100.0)></span>
                </span>
            </header>
            <ul class="combos">{combos.into_iter().map(|combo| view! { <ComboRow combo=combo /> }).collect_view()}</ul>
        </section>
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
    s.in_view.set(Some(InView { fighter: c, input: None }));
    on_cleanup(move || s.in_view.set(None));
    let show_notes = move |()| s.drawer.set(Some(Drawer { write: true, unread: None }));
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
        // a escada em degraus: do Fácil ao Difícil, cada um com o seu progresso
        let ladder = by_difficulty(&c.combos);
        let mut levels: Vec<u8> = ladder.iter().map(|x| x.difficulty).collect();
        levels.dedup();
        levels
            .into_iter()
            .enumerate()
            .map(|(i, d)| {
                let combos: Vec<&'static Combo> = ladder.iter().copied().filter(|x| x.difficulty == d).collect();
                view! { <Rung step=i + 1 difficulty=d combos=combos /> }
            })
            .collect_view()
            .into_any()
    };
    view! {
        <article class="page detail" style=format!("--fighter: {};", c.color)>
            <button type="button" class="link back" on:click=back>"Voltar ao elenco"</button>
            <Stage character=c on_notes=show_notes />

            <div class="detail__cols">
            <div class="detail__guide">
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
                <h2>{game.specials_title}</h2>
                {move_table(&c.specials, format!("Especiais de {}{}", c.name, game.specials_suffix))}
            </section>

            <section class="block">
                <h2>{game.supers_title}</h2>
                {move_table(&c.supers, game.supers_note.into())}
            </section>
            </div>

            <div class="detail__ladder">
            <section class="block">
                <h2>"Combos"</h2>
                {combos}
            </section>

            <OwnCombosBlock character=c />
            <SheetLinks character=c />

            <section class="block">
                <h2>"Minhas notas"</h2>
                {move || {
                    let note = s.note_for(&c.id);
                    let label = if note.is_empty() { "Escrever uma nota" } else { "Editar notas" };
                    view! {
                        {if note.is_empty() {
                            view! { <p class="note note--empty">{format!("Nada anotado sobre {} ainda.", c.name)}</p> }
                        } else {
                            view! { <p class="aside note">{note}</p> }
                        }}
                        <button type="button" class="btn btn--secondary btn--small" on:click=move |_| show_notes(())>
                            {label}
                        </button>
                    }
                }}
            </section>
            </div>
            </div>
        </article>
    }
    .into_any()
}
