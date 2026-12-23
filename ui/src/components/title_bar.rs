//! A barra da janela, desenhada pelo app no lugar da do Windows: o placar de uma luta, com o nome da tela onde
//! o jogo põe o relógio. Só existe no app desktop.
use leptos::ev;
use leptos::ev::MouseEvent;
use leptos::prelude::*;
use send_wrapper::SendWrapper;
use wasm_bindgen::{JsCast, JsValue};

use crate::bridge;
use crate::components::icon::{BrandMark, Icon, IconName};
use crate::state::{AppState, PageId, compact, use_app};

/// O jeito em que a janela está, contado pela casca.
#[derive(Clone, Copy, Default, PartialEq)]
struct Shape {
    maximized: bool,
    fullscreen: bool,
}

impl Shape {
    fn read(v: &JsValue) -> Option<Self> {
        let flag = |key: &str| js_sys::Reflect::get(v, &key.into()).ok()?.as_bool();
        Some(Shape { maximized: flag("maximized")?, fullscreen: flag("fullscreen")? })
    }
}

fn act(action: &'static str) {
    bridge::fire("window_action", bridge::args(&[("action", action.into())]));
}

/// O nome da tela, para o meio da barra.
fn screen(s: AppState) -> String {
    let (page, target) = s.route.get();
    match page {
        PageId::Personagem => {
            target.and_then(|id| s.content().get_character(&id)).map(|c| c.name.clone()).unwrap_or_default()
        }
        PageId::Fichas => "Ficha de matchup".into(),
        PageId::Jogos => "Escolha de jogo".into(),
        PageId::Quiz => "Quiz".into(),
        _ => s.nav_items().iter().find(|(id, _)| *id == page).map(|(_, label)| (*label).to_owned()).unwrap_or_default(),
    }
}

/// A vida do P2 é o que falta aprender: do lutador que está na tela ou, sem um, do jogo todo.
fn left_to_learn(s: AppState) -> (f64, String) {
    let fighter = match s.route.get() {
        (PageId::Personagem, Some(id)) => s.content().get_character(&id),
        _ => s.in_view.get().map(|v| v.fighter),
    };
    let (who, ids): (_, Vec<&str>) = match fighter {
        Some(c) => (c.name.as_str(), c.combos.iter().map(|c| c.id.as_str()).collect()),
        None => (s.current_game().name, s.content().all_combos().iter().map(|c| c.combo.id.as_str()).collect()),
    };
    let done = ids.iter().filter(|id| s.is_learned(id)).count();
    let left = if ids.is_empty() { 1.0 } else { 1.0 - done as f64 / ids.len() as f64 };
    (left, format!("{who}: {done} de {} combos aprendidos", ids.len()))
}

#[component]
fn WindowButton(
    #[prop(into)] label: Signal<&'static str>,
    #[prop(optional)] key: &'static str,
    #[prop(into)] icon: Signal<IconName>,
    #[prop(optional)] class: &'static str,
    #[prop(into)] on_click: Callback<()>,
) -> impl IntoView {
    let tip = move || if key.is_empty() { label.get().to_owned() } else { format!("{} ({key})", label.get()) };
    view! {
        <button
            type="button"
            class=format!("winbtn {class}")
            aria-label=move || label.get()
            aria-keyshortcuts=(!key.is_empty()).then_some(key)
            data-tip=tip
            on:click=move |_| on_click.run(())
        >
            {move || view! { <Icon name=icon.get() /> }}
        </button>
    }
}

#[component]
pub fn TitleBar() -> impl IntoView {
    bridge::available().then(|| view! { <Bar /> })
}

#[component]
fn Bar() -> impl IntoView {
    let s = use_app();
    let shape = RwSignal::new(Shape::default());
    let away = RwSignal::new(!document().has_focus().unwrap_or(true));
    // quem pediu a tela cheia agora ouve como sair dela; quem abriu o app já nela, não
    let asked = StoredValue::new(false);

    let changed = bridge::listen("window:shape", move |p| {
        let Some(now) = Shape::read(&p) else { return };
        let entered = now.fullscreen && !shape.get_untracked().fullscreen;
        shape.set(now);
        if entered && asked.get_value() {
            s.toasts.done("Tela cheia", Some("Para sair: F11 ou o topo da tela".into()));
        }
        asked.set_value(false);
    });
    let changed = SendWrapper::new(changed);
    wasm_bindgen_futures::spawn_local(async move {
        if let Some(now) = bridge::invoke("window_shape", bridge::args(&[])).await.ok().as_ref().and_then(Shape::read) {
            shape.try_set(now);
        }
    });

    let fullscreen = Memo::new(move |_| shape.with(|x| x.fullscreen));
    let maximized = Memo::new(move |_| shape.with(|x| x.maximized));
    // o CSS abre espaço para a barra; na tela cheia ela passa por cima, sem empurrar nada
    Effect::new(move |_| {
        if let Some(root) = document().document_element() {
            let _ = root.class_list().toggle_with_force("framed", !fullscreen.get());
        }
    });

    let toggle_fullscreen = move || {
        asked.set_value(true);
        act("fullscreen");
    };
    let handles = [
        window_event_listener(ev::keydown, move |e| {
            if e.key() == "F11" && !e.repeat() && !e.default_prevented() && !compact() {
                e.prevent_default();
                toggle_fullscreen();
            }
        }),
        window_event_listener(ev::blur, move |_| away.set(true)),
        window_event_listener(ev::focus, move |_| away.set(false)),
    ];
    on_cleanup(move || {
        drop(changed);
        for handle in handles {
            handle.remove();
        }
    });

    // qualquer parte que não é botão arrasta a janela, e dois cliques a maximizam, como em toda janela do Windows
    let grab = move |e: MouseEvent| {
        let on_button = e
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|el| el.closest("button").ok().flatten())
            .is_some();
        if e.button() != 0 || on_button || fullscreen.get_untracked() {
            return;
        }
        e.prevent_default();
        act(if e.detail() == 2 { "maximize" } else { "drag" });
    };

    let life = Memo::new(move |_| left_to_learn(s));
    view! {
        <header
            class="titlebar"
            class:titlebar--over=fullscreen
            class:titlebar--away=away
            aria-label="Janela"
            on:mousedown=grab
        >
            <div class="titlebar__side">
                <span class="titlebar__brand">
                    <BrandMark />
                    "Hit Confirm"
                </span>
                <span class="life" aria-hidden="true"></span>
            </div>
            <p class="titlebar__round" aria-hidden="true">{move || screen(s)}</p>
            <div class="titlebar__side">
                <span
                    class="life life--p2"
                    aria-hidden="true"
                    data-tip=move || life.with(|l| l.1.clone())
                    style=move || format!("--v: {:.3};", life.with(|l| l.0))
                ></span>
                <span class="titlebar__game" aria-hidden="true">{move || s.current_game().name}</span>
                <div class="winbtns">
                    <WindowButton
                        label=Signal::derive(move || if fullscreen.get() { "Sair da tela cheia" } else { "Tela cheia" })
                        key="F11"
                        icon=Signal::derive(move || if fullscreen.get() { IconName::Shrink } else { IconName::Fullscreen })
                        on_click=move |()| toggle_fullscreen()
                    />
                    <WindowButton label="Minimizar" icon=IconName::Minimize on_click=|()| act("minimize") />
                    <Show when=move || !fullscreen.get()>
                        <WindowButton
                            label=Signal::derive(move || if maximized.get() { "Restaurar" } else { "Maximizar" })
                            icon=Signal::derive(move || if maximized.get() { IconName::Restore } else { IconName::Maximize })
                            on_click=|()| act("maximize")
                        />
                    </Show>
                    <WindowButton label="Fechar" icon=IconName::Close class="winbtn--close" on_click=|()| act("close") />
                </div>
            </div>
        </header>
    }
}
