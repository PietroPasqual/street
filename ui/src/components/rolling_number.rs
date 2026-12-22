use leptos::prelude::*;

fn places(value: u32) -> usize {
    value.checked_ilog10().map_or(1, |n| n as usize + 1)
}

/// Contador que rola dígito por dígito, como o placar mecânico de um fliperama. O número inteiro fica em texto,
/// para o leitor de tela e para quem copia; os rolos são só desenho.
#[component]
pub fn RollingNumber(#[prop(into)] value: Signal<u32>, #[prop(default = 1)] digits: usize) -> impl IntoView {
    let count = Memo::new(move |_| digits.max(places(value.get())));
    view! {
        <span class="roll">
            <span class="sr">{move || value.get()}</span>
            <For each=move || (0..count.get()).rev() key=|place| *place let:place>
                <span
                    class="roll__reel"
                    aria-hidden="true"
                    style=move || format!("--d: {};", value.get() / 10u32.pow(place as u32) % 10)
                ></span>
            </For>
        </span>
    }
}
