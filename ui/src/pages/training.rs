use leptos::prelude::*;

#[component]
pub fn Training(initial_combo: Option<String>) -> impl IntoView {
    let _ = initial_combo;
    view! {
        <div class="page training">
            <header class="page__header training__header">
                <h1>"Treino"</h1>
            </header>
        </div>
    }
}
