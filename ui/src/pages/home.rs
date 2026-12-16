use leptos::prelude::*;
use sf6_core::data::{all_combos, characters, get_character};

use crate::components::input_string::InputString;
use crate::state::{PageId, use_app};

/// Os quatro apertos do Hadoken, acesos um por um como no jogo.
const SEQUENCE: [&str; 4] = ["2", "3", "6", "P"];

#[component]
pub fn Home() -> impl IntoView {
    let s = use_app();
    let total = all_combos().len();
    // conta só ids que ainda existem (um combo renomeado não infla o número)
    let done = move || all_combos().iter().filter(|c| s.is_learned(&c.combo.id)).count();
    let last = move || s.progress.with(|p| p.last_character.as_deref().and_then(get_character));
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

    view! {
        <div class="page home">
            <div class="home__top">
                <section class="hero" aria-labelledby="hero-title">
                    <div class="hero__seq" aria-hidden="true">{steps}</div>
                    <h1 id="hero-title" class="hero__title">"Treine o que importa."</h1>
                    <p class="hero__lede">
                        "Ajuste seu controle, entenda como cada personagem funciona e pratique combos testados pela comunidade. Tudo offline, no seu ritmo."
                    </p>
                </section>

                <section class="progress" aria-labelledby="progress-title">
                    <h2 id="progress-title" class="progress__title">"Seu progresso"</h2>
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
                    {move || match last() {
                        Some(c) => {
                            view! {
                                <button
                                    type="button"
                                    class="btn btn--primary continue"
                                    style=format!("--accent: {};", c.color)
                                    on:click=move |_| s.go(PageId::Personagem, Some(c.id.clone()))
                                >
                                    {format!("Continuar com {}", c.name)}
                                </button>
                            }
                                .into_any()
                        }
                        None => {
                            view! {
                                <p class="progress__hint">
                                    "Abra um personagem e ele aparece aqui para você voltar direto."
                                </p>
                            }
                                .into_any()
                        }
                    }}
                </section>
            </div>

            <div class="paths">
                <button type="button" class="path" on:click=move |_| s.go(PageId::Controles, None)>
                    <span class="path__title">"Configurar meu controle"</span>
                    <span class="path__text">
                        "Teclado, controle ou hitbox: layout de botões e ajustes recomendados."
                    </span>
                </button>
                <button type="button" class="path" on:click=move |_| s.go(PageId::Personagens, None)>
                    <span class="path__title">"Escolher personagem"</span>
                    <span class="path__text">
                        {format!("{} lutadores com golpes especiais, pontos fortes e plano de jogo.", characters().len())}
                    </span>
                </button>
                <button type="button" class="path path--strong" on:click=move |_| s.go(PageId::Combos, None)>
                    <span class="path__title">"Treinar combos"</span>
                    <span class="path__text">
                        {format!("{total} combos para praticar, dos mais fáceis aos que gastam barra.")}
                    </span>
                </button>
            </div>
        </div>
    }
}
