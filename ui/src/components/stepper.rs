use leptos::ev::KeyboardEvent;
use leptos::prelude::*;

/// Campo de número com os botões de menos e de mais nos lados.
#[component]
pub fn Stepper(
    id: &'static str,
    label: &'static str,
    /// O que a pessoa digitou; vazio quando o número vem de outro campo.
    typed: RwSignal<String>,
    /// O número que está valendo, de onde os botões partem.
    #[prop(into)]
    now: Signal<u32>,
    max: u32,
) -> impl IntoView {
    let step = move |up: bool| {
        let n = now.get_untracked();
        typed.set(if up { (n + 1).min(max) } else { n.saturating_sub(1) }.to_string());
    };
    let on_key = move |e: KeyboardEvent| {
        let up = match e.key().as_str() {
            "ArrowUp" => true,
            "ArrowDown" => false,
            _ => return,
        };
        e.prevent_default();
        step(up);
    };
    // pelo teclado, quem soma e subtrai são as setas, no próprio campo
    let button = move |up: bool, name: &'static str, sign: &'static str| {
        view! {
            <button
                type="button"
                class="btn btn--secondary btn--icon"
                tabindex="-1"
                aria-label=name
                on:click=move |_| step(up)
            >
                {sign}
            </button>
        }
    };
    view! {
        <div class="field">
            <label for=id>{label}</label>
            <div class="stepper">
                {button(false, "Um a menos", "−")}
                <input
                    id=id
                    type="number"
                    min="0"
                    max=max.to_string()
                    inputmode="numeric"
                    placeholder=move || now.get().to_string()
                    prop:value=move || typed.get()
                    on:input=move |e| typed.set(event_target_value(&e))
                    on:keydown=on_key
                />
                {button(true, "Um a mais", "+")}
            </div>
        </div>
    }
}
