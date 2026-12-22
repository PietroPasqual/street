use leptos::prelude::*;
use sf6_core::data::GlossaryItem;

/// Siglas e sinais da notação com o que cada um quer dizer.
#[component]
pub fn Glossary(#[prop(into)] items: Vec<&'static GlossaryItem>) -> impl IntoView {
    let items = items
        .into_iter()
        .map(|g| view! { <div><dt>{g.term.clone()}</dt><dd>{g.meaning.clone()}</dd></div> })
        .collect_view();
    view! { <dl class="glossary">{items}</dl> }
}
