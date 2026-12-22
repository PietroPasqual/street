use leptos::ev::MouseEvent;
use leptos::prelude::*;
use send_wrapper::SendWrapper;
use sf6_core::hud::{HudPrefs, MAX_OPACITY, MIN_OPACITY, Mode, OPACITY_STEP, Place, RELEASE_SHORTCUT};
use std::time::Duration;
use wasm_bindgen::{JsCast, JsValue};

use crate::bridge;
use crate::components::icon::{Icon, IconName};
use crate::state::use_app;

/// Quanto tempo um aviso cobre a janela compacta.
const NOTE_MS: u64 = 5_000;

/// Um aviso curto por cima da janela compacta.
#[derive(Clone, PartialEq)]
struct Note {
    id: u32,
    text: String,
    error: bool,
}

/// A janela compacta: ligada ou não, escondida e com os cliques passando para o jogo.
#[derive(Clone, Copy)]
pub struct Compact {
    pub on: RwSignal<bool>,
    hidden: RwSignal<bool>,
    through: RwSignal<bool>,
    note: RwSignal<Option<Note>>,
    seq: StoredValue<u32>,
}

/// Classes e opacidade no `<html>`: o CSS esconde o resto do app e deixa só a janela compacta.
fn apply_root(on: bool, hidden: bool, opacity: u8) {
    let Some(root) = document().document_element() else { return };
    let list = root.class_list();
    let _ = list.toggle_with_force("compact", on);
    let _ = list.toggle_with_force("compact--hidden", on && hidden);
    if let Some(el) = root.dyn_ref::<web_sys::HtmlElement>() {
        let _ = if on {
            el.style().set_property("--hud-alpha", &format!("{:.2}", f64::from(opacity) / 100.0))
        } else {
            el.style().remove_property("--hud-alpha").map(|_| ())
        };
    }
}

fn set_compact(on: bool, mode: Mode, at: Option<Place>) {
    let at = at.map_or(JsValue::NULL, |p| bridge::args(&[("x", JsValue::from(p.x)), ("y", JsValue::from(p.y))]));
    bridge::fire(
        "set_compact",
        bridge::args(&[("on", JsValue::from_bool(on)), ("mode", JsValue::from_str(mode.id())), ("at", at)]),
    );
}

impl Compact {
    /// Uma por tela: ao sair dela, a janela volta ao tamanho normal. O tamanho e o lugar seguem o `mode`.
    pub fn new(#[allow(clippy::needless_pass_by_value)] mode: Signal<Mode>) -> Self {
        let app = use_app();
        let prefs = app.hud;
        let c = Compact {
            on: RwSignal::new(false),
            hidden: RwSignal::new(false),
            through: RwSignal::new(false),
            note: RwSignal::new(None),
            seq: StoredValue::new(0),
        };

        // só ligar, desligar e trocar de modo mexem na janela; a opacidade e o lugar salvo, não
        let window = Memo::new(move |_| (c.on.get(), mode.get()));
        Effect::new(move |prev: Option<bool>| {
            let (on, mode) = window.get();
            if on || prev == Some(true) {
                set_compact(on, mode, prefs.with_untracked(|p| p.place(mode)));
            }
            on
        });
        let opacity = Memo::new(move |_| prefs.with(|p| p.opacity));
        Effect::new(move |_| apply_root(c.on.get(), c.hidden.get(), opacity.get()));
        Effect::new(move |_| {
            if c.on.get() {
                if let Some(main) = app.main_ref.get_untracked() {
                    main.set_scroll_top(0);
                }
            } else {
                // a casca também devolve os cliques por conta própria
                c.hidden.set(false);
                c.through.set(false);
                c.note.set(None);
            }
        });

        // escondida, a janela continua lá: sem deixar os cliques passarem, ela taparia um pedaço do jogo
        let ignoring = Memo::new(move |_| c.on.get() && (c.hidden.get() || c.through.get()));
        Effect::new(move |prev: Option<bool>| {
            let now = ignoring.get();
            if prev.unwrap_or(false) != now {
                wasm_bindgen_futures::spawn_local(async move {
                    let res = bridge::invoke("set_click_through", bridge::args(&[("on", now.into())])).await;
                    let Err(e) = res else { return };
                    if now {
                        c.hidden.try_set(false);
                        c.through.try_set(false);
                        c.say(e.as_string().unwrap_or_else(|| "Não deu para deixar os cliques passarem.".into()), true);
                    }
                });
            }
            now
        });

        // o atalho global traz a janela e os cliques de volta
        let released = bridge::listen("hud:click-through", move |p| {
            if p.as_bool() == Some(false) {
                c.hidden.set(false);
                c.through.set(false);
            }
        });
        let moved = bridge::listen("hud:moved", move |p| {
            let axis = |k: &str| js_sys::Reflect::get(&p, &k.into()).ok()?.as_f64();
            if let (Some(x), Some(y)) = (axis("x"), axis("y")) {
                let at = Place { x: x as i32, y: y as i32 };
                prefs.update(|p| *p = p.moved(mode.get_untracked(), at));
            }
        });
        let listeners = SendWrapper::new((released, moved));
        on_cleanup(move || {
            drop(listeners);
            apply_root(false, false, 0);
            bridge::fire("set_click_through", bridge::args(&[("on", JsValue::FALSE)]));
            set_compact(false, Mode::Train, None);
        });
        c
    }

    /// Esconde ou mostra, sem tirar a leitura do ar.
    pub fn toggle_hidden(self) {
        if self.on.get_untracked() {
            self.hidden.update(|h| *h = !*h);
        }
    }

    fn toggle_through(self) {
        self.through.update(|t| *t = !*t);
        if self.through.get_untracked() {
            self.say(format!("{RELEASE_SHORTCUT} devolve os cliques"), false);
        }
    }

    /// Um aviso por cima da janela compacta, por uns segundos.
    pub fn say(self, text: String, error: bool) {
        let Some(id) = self.seq.try_get_value().map(|n| n + 1) else { return };
        self.seq.set_value(id);
        self.note.set(Some(Note { id, text, error }));
        set_timeout(
            move || {
                if self.note.try_with_untracked(|n| n.as_ref().map(|n| n.id)).flatten() == Some(id) {
                    self.note.set(None);
                }
            },
            Duration::from_millis(NOTE_MS),
        );
    }
}

/// Botão "Janela compacta": deixa o app pequeno e por cima do jogo. Só aparece no app desktop.
#[component]
pub fn CompactButton(compact: Compact) -> impl IntoView {
    bridge::available().then(|| {
        view! {
            <button
                type="button"
                class="btn btn--secondary compact-toggle"
                aria-pressed=move || compact.on.get().to_string()
                on:click=move |_| compact.on.update(|c| *c = !*c)
            >
                "Janela compacta"
            </button>
        }
    })
}

/// Quanto do jogo aparece atrás da janela compacta, e os efeitos do app. Só no app desktop.
#[component]
pub fn CompactLook() -> impl IntoView {
    let prefs = use_app().hud;
    bridge::available().then(|| {
        view! {
            <label class="look">
                <span>"Fundo da janela compacta"</span>
                <input
                    type="range"
                    min=MIN_OPACITY
                    max=MAX_OPACITY
                    step=OPACITY_STEP
                    prop:value=move || prefs.with(|p| p.opacity).to_string()
                    on:input=move |e| {
                        if let Ok(v) = event_target_value(&e).parse::<u8>() {
                            prefs.update(|p| *p = HudPrefs { opacity: v, ..*p }.clamped());
                        }
                    }
                />
                <output class="look__value">{move || format!("{}%", prefs.with(|p| p.opacity))}</output>
            </label>
            <button
                type="button"
                class="btn btn--secondary btn--small look__calm"
                title="Desliga feixe, brilhos e texturas no app todo"
                aria-pressed=move || prefs.with(|p| p.calm).to_string()
                on:click=move |_| prefs.update(|p| p.calm = !p.calm)
            >
                "Desempenho máximo"
            </button>
        }
    })
}

/// Botão só com desenho da barra da janela compacta; o nome aparece ao parar o mouse nele.
#[component]
pub fn HudButton(
    #[prop(into)] label: Signal<String>,
    icon: IconName,
    /// Para os botões que ligam e desligam.
    #[prop(optional, into)]
    pressed: Option<Signal<bool>>,
    #[prop(into)] on_click: Callback<()>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            class="hud__btn"
            aria-label=move || label.get()
            title=move || label.get()
            aria-pressed=move || pressed.map(|p| p.get().to_string())
            on:click=move |_| on_click.run(())
        >
            <Icon name=icon />
        </button>
    }
}

/// A janela compacta. O conteúdo vem da tela; os botões só aparecem com o mouse em cima ou pelo teclado,
/// e qualquer parte que não é botão arrasta a janela.
#[component]
pub fn CompactHud(
    compact: Compact,
    #[prop(into)] mode: Signal<Mode>,
    /// Botões próprios da tela, antes dos comuns.
    #[prop(into)]
    actions: ViewFn,
    children: ChildrenFn,
) -> impl IntoView {
    let children = StoredValue::new(children);
    let actions = StoredValue::new(actions);
    let drag = move |e: MouseEvent| {
        let on_button = e
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|el| el.closest("button").ok().flatten())
            .is_some();
        if e.button() == 0 && !on_button {
            e.prevent_default();
            bridge::fire("drag_compact", bridge::args(&[]));
        }
    };
    view! {
        <Show when=move || compact.on.get()>
            <section
                class=move || format!("hud hud--{}", mode.get().id())
                aria-label="Janela compacta"
                data-testid="hud"
                on:mousedown=drag
            >
                {children.with_value(|c| c())}
                <div class="hud__bar" role="toolbar" aria-label="Opções da janela compacta">
                    {actions.with_value(ViewFn::run)}
                    <HudButton
                        label=format!("Cliques passam para o jogo ({RELEASE_SHORTCUT} os devolve)")
                        icon=IconName::Through
                        pressed=compact.through
                        on_click=move |()| compact.toggle_through()
                    />
                    <HudButton label="Voltar ao tamanho normal" icon=IconName::Expand on_click=move |()| compact.on.set(false) />
                </div>
                {move || {
                    compact.note.get().map(|n| {
                        view! {
                            <p class="hud__note" class:hud__note--error=n.error role=if n.error { "alert" } else { "status" }>
                                {n.text}
                            </p>
                        }
                    })
                }}
            </section>
        </Show>
    }
}
