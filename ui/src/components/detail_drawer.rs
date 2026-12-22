use std::time::Duration;

use leptos::html::{Aside, H2, H3, Textarea};
use leptos::prelude::*;
use sf6_core::data::{Character, GlossaryItem};
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::components::glossary::Glossary;
use crate::components::icon::{Icon, IconName};
use crate::components::input_string::InputString;
use crate::components::notes::NotesEditor;
use crate::state::{Drawer, use_app};

/// Tempo da saída (`--t-panel`): só depois dela a gaveta deixa de existir.
const CLOSING: Duration = Duration::from_millis(320);

/// Gaveta de notas e legenda, à direita. Não é modal: o que está atrás continua valendo, inclusive a leitura do Treino.
#[component]
pub fn DetailDrawer() -> impl IntoView {
    let s = use_app();
    let open = Signal::derive(move || s.drawer.with(Option::is_some));
    view! {
        <AnimatedShow when=open show_class="drawer-slot" hide_class="drawer-slot drawer-slot--out" hide_delay=CLOSING>
            <Panel />
        </AnimatedShow>
    }
}

fn active_element() -> Option<HtmlElement> {
    document().active_element()?.dyn_into().ok()
}

#[component]
fn Panel() -> impl IntoView {
    let s = use_app();
    let panel = NodeRef::<Aside>::new();
    let heading = NodeRef::<H2>::new();
    let reason = NodeRef::<H3>::new();
    let field = NodeRef::<Textarea>::new();
    // quem abriu, para o foco voltar para lá
    let opener = StoredValue::new_local(None::<HtmlElement>);
    // enquanto a gaveta sai, ela continua mostrando o que mostrava
    let shown =
        Memo::new(move |last: Option<&Drawer>| s.drawer.get().unwrap_or_else(|| last.cloned().unwrap_or_default()));
    let fighter = Memo::new(move |_| {
        let last = move || s.progress.with(|p| p.last_character.clone());
        s.in_view.get().map(|v| v.fighter.id.clone()).or_else(last)
    });
    let fighter = move || fighter.get().and_then(|id| s.content().get_character(&id));

    Effect::new(move |was_open: Option<bool>| {
        let Some(panel) = panel.get() else { return false };
        let inside = active_element().is_some_and(|el| panel.contains(Some(&el)));
        let Some(drawer) = s.drawer.get() else {
            // só devolve o foco se ele ainda estava aqui: a pessoa pode já ter clicado em outro lugar
            if inside {
                let back = opener.get_value().filter(|el| el.is_connected());
                if let Some(target) = back.or_else(|| s.main_ref.get_untracked().map(|m| m.unchecked_into())) {
                    let _ = target.focus();
                }
            }
            return false;
        };
        // trocar de tela só tira o que era da tela antiga: o foco fica com a tela nova
        if was_open == Some(true) && drawer == Drawer::default() {
            return true;
        }
        if !inside {
            opener.set_value(active_element());
        }
        // no Treino o foco nunca cai sozinho no campo: os golpes seriam digitados nas notas
        let target: Option<HtmlElement> = if drawer.write {
            field.get_untracked().map(|f| f.unchecked_into())
        } else if drawer.unread.is_some() {
            reason.get().map(|h| h.unchecked_into())
        } else {
            heading.get().map(|h| h.unchecked_into())
        };
        if let Some(target) = target {
            let _ = target.focus();
        }
        true
    });

    view! {
        <aside class="drawer" node_ref=panel aria-labelledby="gaveta-titulo">
            <header class="drawer__head">
                <h2 id="gaveta-titulo" tabindex="-1" node_ref=heading>"Notas e legenda"</h2>
                <button type="button" class="btn btn--secondary btn--small" on:click=move |_| s.drawer.set(None)>
                    "Fechar"
                </button>
            </header>
            {move || {
                shown.get().unread.map(|(step, why)| view! {
                    <section class="drawer__why">
                        <h3 tabindex="-1" node_ref=reason>
                            <Icon name=IconName::Warning />
                            "Por que este passo é tracejado"
                        </h3>
                        <InputString input=step />
                        <p>{why}</p>
                        <p>"Faça o golpe no jogo e siga: a tentativa conta pelos outros passos."</p>
                    </section>
                })
            }}
            {move || fighter().map(|c| view! { <NotesEditor character=c field=field /> })}
            <Legend fighter=Signal::derive(fighter) />
        </aside>
    }
}

/// O que cada sinal e sigla quer dizer: primeiro os do combo na tela, depois os outros do jogo.
#[component]
fn Legend(fighter: Signal<Option<&'static Character>>) -> impl IntoView {
    let s = use_app();
    let notation = s.notation();
    let links = notation
        .link_signs()
        .iter()
        .map(|&sign| {
            let link = notation.link(sign);
            view! {
                <li>
                    <span class=format!("joint joint--{}", link.id()) aria-hidden="true">{sign}</span>
                    <span>{link.meaning()}</span>
                </li>
            }
        })
        .collect_view();
    let reads = s.current_game().reads_inputs;
    view! {
        <section class="drawer__part">
            <h3>"Entre um golpe e outro"</h3>
            <ul class="drawer__links">{links}</ul>
            {reads.then(|| view! {
                <p class="drawer__dashed">
                    <span class="drawer__sample" aria-hidden="true"></span>
                    "Passo tracejado: o app não consegue conferir. Clique no aviso dele, no Treino, para saber por quê."
                </p>
            })}
        </section>
        {move || {
            let content = s.content();
            let input = s.in_view.get().and_then(|v| v.input);
            let here = content.explained_in(input, notation);
            let own = fighter.get().map_or_else(Vec::new, |c| {
                let moves = c.specials.iter().chain(&c.supers).chain(&c.key_moves).map(|m| m.input.as_str());
                content.explained_in(moves.chain(c.combos.iter().map(|x| x.input.as_str())), notation)
            });
            let rest: Vec<&'static GlossaryItem> = content
                .glossary()
                .iter()
                .filter(|g| !g.is_link() && !here.contains(g) && (!g.is_stance() || own.contains(g)))
                .collect();
            let title = if here.is_empty() { "Siglas e direções" } else { "Outras siglas e direções" };
            view! {
                {(!here.is_empty()).then(|| view! {
                    <section class="drawer__part">
                        <h3>"Neste combo"</h3>
                        <Glossary items=here />
                    </section>
                })}
                <section class="drawer__part">
                    <h3>{title}</h3>
                    <Glossary items=rest />
                </section>
            }
        }}
    }
}
