use leptos::prelude::*;

/// Controle deslizante. O CSS enche o trilho até onde ele está (`--v`, de 0 a 1).
#[component]
pub fn Slider(
    #[prop(into)] value: Signal<f64>,
    min: f64,
    max: f64,
    step: f64,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(into)] on_input: Callback<f64>,
) -> impl IntoView {
    view! {
        <input
            type="range"
            min=min.to_string()
            max=max.to_string()
            step=step.to_string()
            disabled=move || disabled.get()
            prop:value=move || value.get().to_string()
            style=move || format!("--v: {:.3};", ((value.get() - min) / (max - min)).clamp(0.0, 1.0))
            on:input=move |e| {
                if let Ok(v) = event_target_value(&e).parse() {
                    on_input.run(v);
                }
            }
        />
    }
}
