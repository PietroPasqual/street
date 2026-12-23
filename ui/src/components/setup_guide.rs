use leptos::prelude::*;
use sf6_core::data::{Combo, Situation, situation_label};
use sf6_core::input::combo::Step;
use sf6_core::setup::{Setting, training_setup};

fn settings(list: Vec<Setting>) -> impl IntoView {
    view! {
        <dl class="setup__list">
            {list.into_iter().map(|s| view! { <div><dt>{s.option}</dt><dd>{s.how}</dd></div> }).collect_view()}
        </dl>
    }
}

/// Como deixar o Modo de Treinamento do jogo para o combo escolhido. Fica aberto ao trocar de combo.
#[component]
pub fn SetupGuide(
    #[prop(into)] combo: Signal<&'static Combo>,
    #[prop(into)] steps: Signal<Vec<Step>>,
) -> impl IntoView {
    let label = move || situation_label(combo.get().situation.unwrap_or(Situation::Confirmacao));
    view! {
        <details class="setup" data-testid="setup">
            <summary>"Como deixar o jogo para treinar: " {label}</summary>
            {move || {
                let combo = combo.get();
                let setup = steps.with(|st| training_setup(combo, st));
                view! {
                    {combo.when.clone().map(|w| view! { <p class="setup__when"><strong>"Quando usar: "</strong>{w}</p> })}
                    <div class="setup__parts">
                        <section aria-label="Primeiro, a execução">
                            <h2>"Primeiro, a execução"</h2>
                            <p>"O boneco não muda. Acerte 10 seguidos antes de passar para a segunda parte."</p>
                            {settings(setup.learn)}
                        </section>
                        <section aria-label="Depois, a decisão">
                            <h2>"Depois, a decisão"</h2>
                            <p>{setup.goal}</p>
                            {settings(setup.real)}
                            {setup.caveat.map(|c| view! { <p class="aside aside--bare aside--warn setup__caveat">{c}</p> })}
                        </section>
                    </div>
                }
            }}
            <p class="setup__note">
                "No jogo, essas opções ficam no menu de pausa do Modo de Treinamento. Em Configurações do Treino Simples há presets prontos, e em Configurações de Atalho dá para pôr o reinício e o Replay num botão. Entre aspas está o nome da opção em inglês, tirado de guias da comunidade: no seu jogo o texto pode estar um pouco diferente."
            </p>
        </details>
    }
}
