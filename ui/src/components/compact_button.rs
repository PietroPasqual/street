use leptos::prelude::*;
use send_wrapper::SendWrapper;
use sf6_core::hud::{
    HUD_KEY, HudPrefs, HudShape, MAX_OPACITY, MIN_OPACITY, OPACITY_STEP, RELEASE_SHORTCUT, load_hud, save_hud,
};
use wasm_bindgen::{JsCast, JsValue};

use crate::{bridge, storage};

/// Classes e transparência no `<html>`: o CSS esconde o resto do app e pinta o fundo com a opacidade escolhida.
fn apply_root(on: bool, prefs: HudPrefs) {
    let Some(root) = document().document_element() else { return };
    let list = root.class_list();
    let _ = list.toggle_with_force("compact", on);
    let _ = list.toggle_with_force("compact--strip", on && prefs.shape == HudShape::Strip);
    if let Some(el) = root.dyn_ref::<web_sys::HtmlElement>() {
        let style = el.style();
        if on {
            let _ = style.set_property("--hud-alpha", &format!("{:.2}", f64::from(prefs.opacity) / 100.0));
        } else {
            let _ = style.remove_property("--hud-alpha");
        }
    }
}

fn set_compact(on: bool, shape: HudShape) {
    bridge::fire(
        "set_compact",
        bridge::args(&[("on", JsValue::from_bool(on)), ("shape", JsValue::from_str(shape.id()))]),
    );
}

/// Botão "Janela compacta": deixa o app pequeno e por cima do jogo. Só aparece no app desktop;
/// ao sair da tela, a janela volta ao tamanho normal. Compacta, ganha uma barra com o formato
/// (cartão ou faixa), a opacidade do fundo e a opção de deixar os cliques passarem para o jogo.
#[component]
pub fn CompactButton() -> impl IntoView {
    let compact = RwSignal::new(false);
    let prefs = RwSignal::new(load_hud(storage::get(HUD_KEY).as_deref()));
    let shape = Memo::new(move |_| prefs.get().shape);
    let click_through = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);

    // trocar a opacidade não mexe no tamanho da janela: só o formato vai para a casca
    Effect::new(move |prev: Option<(bool, HudShape)>| {
        let next = (compact.get(), shape.get());
        if prev.is_some() || next.0 {
            set_compact(next.0, next.1);
        }
        next
    });
    Effect::new(move |_| apply_root(compact.get(), prefs.get()));
    Effect::new(move |first: Option<()>| {
        let p = prefs.get();
        if first.is_some() {
            storage::set(HUD_KEY, &save_hud(&p));
        }
    });
    // sair da janela compacta devolve os cliques (a casca também faz isso por conta própria)
    Effect::new(move |_| {
        if !compact.get() {
            click_through.set(false);
            error.set(None);
        }
    });

    // o atalho global devolveu os cliques: a casca avisa para o botão voltar a "desligado"
    let listener = bridge::listen("hud:click-through", move |p| {
        if p.as_bool() == Some(false) {
            click_through.set(false);
        }
    });
    let listener = SendWrapper::new(listener);
    on_cleanup(move || {
        drop(listener);
        apply_root(false, HudPrefs::default());
        bridge::fire("set_click_through", bridge::args(&[("on", JsValue::FALSE)]));
        set_compact(false, HudShape::Card);
    });

    let toggle_click_through = move |_| {
        let on = !click_through.get_untracked();
        error.set(None);
        click_through.set(on);
        wasm_bindgen_futures::spawn_local(async move {
            let res = bridge::invoke("set_click_through", bridge::args(&[("on", JsValue::from_bool(on))])).await;
            if let Err(e) = res {
                click_through.set(false);
                if on {
                    let msg = e.as_string().unwrap_or_else(|| "Não deu para deixar os cliques passarem.".to_owned());
                    error.set(Some(msg));
                }
            }
        });
    };

    let shape_button = move |s: HudShape, label: &'static str| {
        view! {
            <button
                type="button"
                class="hud__seg"
                aria-pressed=move || (shape.get() == s).to_string()
                on:click=move |_| prefs.update(|p| p.shape = s)
            >
                {label}
            </button>
        }
    };

    bridge::available().then(|| {
        view! {
            <button
                type="button"
                class="btn btn--secondary compact-toggle"
                aria-pressed=move || compact.get().to_string()
                on:click=move |_| compact.update(|c| *c = !*c)
            >
                "Janela compacta"
            </button>
            <Show when=move || compact.get()>
                <div
                    class="hud"
                    class:hud--through=move || click_through.get()
                    role="toolbar"
                    aria-label="Opções da janela compacta"
                >
                    <div class="hud__group" role="group" aria-label="Formato">
                        {shape_button(HudShape::Card, "Cartão")}
                        {shape_button(HudShape::Strip, "Faixa")}
                    </div>
                    <label class="hud__range">
                        <span>"Fundo"</span>
                        <input
                            type="range"
                            min=MIN_OPACITY
                            max=MAX_OPACITY
                            step=OPACITY_STEP
                            prop:value=move || prefs.get().opacity.to_string()
                            on:input=move |e| {
                                if let Ok(v) = event_target_value(&e).parse::<u8>() {
                                    prefs.update(|p| *p = HudPrefs { opacity: v, ..*p }.clamped());
                                }
                            }
                        />
                        <output class="hud__value">{move || format!("{}%", prefs.get().opacity)}</output>
                    </label>
                    <button
                        type="button"
                        class="hud__seg"
                        aria-pressed=move || click_through.get().to_string()
                        title=format!("Os cliques vão para o jogo; {RELEASE_SHORTCUT} os devolve")
                        on:click=toggle_click_through
                    >
                        "Cliques passam"
                    </button>
                    // com os cliques passando, a barra não aceita clique: a dica do atalho fica à vista
                    <Show when=move || click_through.get()>
                        <span class="hud__hint">
                            <kbd>{RELEASE_SHORTCUT}</kbd>
                            " devolve os cliques"
                        </span>
                    </Show>
                    <button type="button" class="hud__exit" on:click=move |_| compact.set(false)>
                        "Sair"
                    </button>
                    {move || error.get().map(|m| view! { <p class="hud__error" role="alert">{m}</p> })}
                </div>
            </Show>
        }
    })
}
