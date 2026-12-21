use leptos::prelude::*;
use sf6_core::data::{Combo, Move, difficulty_label};
use sf6_core::filters::by_difficulty;

use crate::components::art::Portrait;
use crate::components::combo_row::ComboRow;
use crate::components::input_string::InputString;
use crate::components::main_button::MainButton;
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
                    <MainButton character=c />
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
                <h2>{game.specials_title}</h2>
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

            <section class="block">
                <h2>"Minhas notas"</h2>
                {
                    let note_id = c.id.clone();
                    let note_id_blur = c.id.clone();
                    let draft = RwSignal::new(s.note_for(&c.id));
                    let save_seq = StoredValue::new(0u32);
                    view! {
                        <label class="notes">
                            <span class="sr">{format!("Anotações pessoais para {}", c.name)}</span>
                            <textarea
                                rows="4"
                                placeholder="Anote ideias de matchup, okizeme, punições ou lembretes deste lutador..."
                                prop:value=move || draft.get()
                                on:input=move |e| {
                                    let val = event_target_value(&e);
                                    draft.set(val.clone());
                                    let seq = save_seq.get_value().wrapping_add(1);
                                    save_seq.set_value(seq);
                                    let id = note_id.clone();
                                    set_timeout(
                                        move || {
                                            if save_seq.get_value() == seq {
                                                s.set_note(&id, &val);
                                            }
                                        },
                                        std::time::Duration::from_millis(400),
                                    );
                                }
                                on:blur=move |_| {
                                    save_seq.set_value(save_seq.get_value().wrapping_add(1));
                                    s.set_note(&note_id_blur, &draft.get_untracked());
                                }
                            />
                        </label>
                    }
                }
            </section>
        </article>
    }
    .into_any()
}
