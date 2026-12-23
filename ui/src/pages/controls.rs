use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use sf6_core::data::LayoutKey;

use crate::components::glossary::Glossary;
use crate::state::use_app;

/// Acima disto a tecla é uma sequência, e pede a linha larga.
const ONE_KEY: usize = 14;

fn keymap(keys: &[LayoutKey]) -> impl IntoView + use<> {
    let long = keys.iter().any(|k| k.key.chars().count() > ONE_KEY);
    let rows = keys
        .iter()
        .map(|k| view! { <li><kbd>{k.key.clone()}</kbd><span>{k.action.clone()}</span></li> })
        .collect_view();
    view! { <ul class="keymap" class:keymap--long=long>{rows}</ul> }
}

#[component]
pub fn Controls() -> impl IntoView {
    let content = use_app().content();
    let tab = RwSignal::new(0usize);
    let all = content.devices();

    let on_key = move |e: KeyboardEvent, index: usize| {
        if all.is_empty() {
            return;
        }
        let next = match e.key().as_str() {
            "ArrowRight" => (index + 1) % all.len(),
            "ArrowLeft" => (index + all.len() - 1) % all.len(),
            "Home" => 0,
            "End" => all.len() - 1,
            _ => return,
        };
        tab.set(next);
        if let Some(el) = document().get_element_by_id(&format!("tab-{}", all[next].id))
            && let Ok(el) = wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(el)
        {
            let _ = el.focus();
        }
    };

    let tabs = all
        .iter()
        .enumerate()
        .map(|(i, d)| {
            view! {
                <button
                    id=format!("tab-{}", d.id)
                    role="tab"
                    type="button"
                    aria-selected=move || (tab.get() == i).to_string()
                    aria-controls="device-panel"
                    tabindex=move || if tab.get() == i { "0" } else { "-1" }
                    on:click=move |_| tab.set(i)
                    on:keydown=move |e| on_key(e, i)
                >
                    {d.name.clone()}
                </button>
            }
        })
        .collect_view();

    let panel = move || {
        let device = &all[tab.get()];
        view! {
            <section
                id="device-panel"
                role="tabpanel"
                aria-labelledby=format!("tab-{}", device.id)
                class="device"
            >
                <p class="device__intro">{device.intro.clone()}</p>

                <div class="device__side">
                    <h2>{device.layout_title.clone().unwrap_or_else(|| "Layout recomendado".into())}</h2>
                    {keymap(&device.layout)}
                    {device
                        .more
                        .iter()
                        .map(|group| view! { <h2>{group.title.clone()}</h2> {keymap(&group.layout)} })
                        .collect_view()}
                </div>

                <div class="device__side">
                    <h2>"Ajustes"</h2>
                    <table class="settings">
                        <tbody>
                            {device
                                .settings
                                .iter()
                                .map(|s| {
                                    view! {
                                        <tr>
                                            <th scope="row">{s.label.clone()}</th>
                                            <td>
                                                <strong>{s.value.clone()}</strong>
                                                <span>{s.why.clone()}</span>
                                            </td>
                                        </tr>
                                    }
                                })
                                .collect_view()}
                        </tbody>
                    </table>

                    <h2>"Dicas de execução"</h2>
                    <ul class="tips">{device.tips.iter().map(|t| view! { <li>{t.clone()}</li> }).collect_view()}</ul>
                </div>
            </section>
        }
    };

    view! {
        <div class="page">
            <header class="page__header">
                <h1>"Controles"</h1>
                <p class="page__lede">
                    "Escolha o que você usa para jogar. Cada guia traz um layout de botões, os ajustes que fazem diferença e dicas para os comandos."
                </p>
            </header>

            <div role="tablist" aria-label="Tipo de controle" class="segmented tabs">{tabs}</div>

            {panel}

            {(!content.control_types().is_empty()).then(|| {
                let heading = format!("Clássico ou {}?", use_app().current_game().modern_label);
                view! {
            <section class="block">
                <h2>{heading}</h2>
                <div class="compare">
                    {content.control_types()
                        .iter()
                        .map(|c| {
                            view! {
                                <article class="compare__col">
                                    <h3>{c.name.clone()}</h3>
                                    <p>{c.summary.clone()}</p>
                                    <ul class="pros">{c.pros.iter().map(|p| view! { <li>{p.clone()}</li> }).collect_view()}</ul>
                                    <ul class="cons">{c.cons.iter().map(|p| view! { <li>{p.clone()}</li> }).collect_view()}</ul>
                                </article>
                            }
                        })
                        .collect_view()}
                </div>
            </section>
            }})}

            <section class="block">
                <h2>"Como ler os comandos"</h2>
                <Glossary items={content.glossary().iter().collect::<Vec<_>>()} />
            </section>
        </div>
    }
}
