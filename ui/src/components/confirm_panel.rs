use leptos::prelude::*;
use sf6_core::confirm::{Round, Score};
use sf6_core::session::Tally;

/// Abaixo disto quase ninguém vê o sinal e decide a tempo.
const TIGHT: u32 = 20;

fn count(t: Tally) -> String {
    if t.attempts == 0 { "–".to_owned() } else { format!("{} de {}", t.hits, t.attempts) }
}

/// O sinal do treino de confirmação e a conta de quem treina.
/// O sinal muda de palavra e de forma, e não só de cor; quem usa leitor de tela o ouve no resultado do quadro.
#[component]
pub fn ConfirmPanel(
    #[prop(into)] round: Signal<Option<Round>>,
    #[prop(into)] score: Signal<Score>,
    /// Frames entre o sinal e a última hora de cancelar.
    #[prop(into)]
    window: Signal<Option<u32>>,
) -> impl IntoView {
    let call = Memo::new(move |_| round.with(|r| r.and_then(|r| r.signal_at.map(|_| r.hit))));
    view! {
        <div class="confirm">
            <div
                class="call"
                class:call--hit=move || call.get() == Some(true)
                class:call--block=move || call.get() == Some(false)
                data-testid="call"
                aria-hidden="true"
            >
                {move || match call.get() {
                    Some(true) => view! { <strong>"Acertou"</strong> <span>"termine o combo"</span> }.into_any(),
                    Some(false) => view! { <strong>"Defendeu"</strong> <span>"segure"</span> }.into_any(),
                    None => view! { <span>"O sinal aparece aqui quando o primeiro golpe encosta"</span> }.into_any(),
                }}
            </div>
            <dl class="confirm__score" data-testid="score">
                <div>
                    <dt>"Terminou no acerto"</dt>
                    <dd>{move || score.with(|s| count(s.hit))}</dd>
                </div>
                <div>
                    <dt>"Segurou na defesa"</dt>
                    <dd>{move || score.with(|s| count(s.blocked))}</dd>
                </div>
                <div>
                    <dt>"Reação média"</dt>
                    <dd>{move || score.with(|s| s.reaction().map_or_else(|| "–".to_owned(), |f| format!("{f}f")))}</dd>
                </div>
            </dl>
            <p class="board__hint">
                "Treine isto aqui, sem o jogo: o app sorteia o resultado, porque não vê a tela. "
                {move || window.get().map(|f| {
                    let short = if f < TIGHT { " É pouco para reagir: comece por um combo com mais tempo." } else { "" };
                    format!("Neste combo há cerca de {f}f para decidir.{short}")
                })}
            </p>
        </div>
    }
}
