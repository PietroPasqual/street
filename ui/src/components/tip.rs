//! As dicas do app: uma placa só, para qualquer peça com `data-tip`. Aparece quando o ponteiro para em cima da peça ou
//! quando o foco chega nela pelo teclado.
use std::time::Duration;

use leptos::ev;
use leptos::html::Div;
use leptos::leptos_dom::helpers::TimeoutHandle;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, EventTarget};

use crate::state::compact;

const ID: &str = "dica";
const WAIT: Duration = Duration::from_millis(450);
/// Entre a dica e a peça, e entre ela e a borda da janela.
const GAP: f64 = 8.0;
/// Acima disto o texto pede um cartão de várias linhas em vez de uma placa.
const ONE_LINE: usize = 44;

fn owner(target: Option<EventTarget>) -> Option<Element> {
    let el = target?.dyn_into::<Element>().ok()?.closest("[data-tip]").ok()??;
    el.get_attribute("data-tip").is_some_and(|t| !t.is_empty()).then_some(el)
}

#[derive(Clone, Copy)]
struct Tips {
    /// De quem é a dica que está na tela ou a caminho dela.
    at: StoredValue<Option<Element>, LocalStorage>,
    text: RwSignal<String>,
    shown: RwSignal<bool>,
    timer: StoredValue<Option<TimeoutHandle>>,
}

impl Tips {
    fn hide(self) {
        if let Some(timer) = self.timer.get_value() {
            timer.clear();
            self.timer.set_value(None);
        }
        self.shown.set(false);
    }

    /// O ponteiro ou o foco foi para `next`. Com uma dica já aberta, a da peça ao lado vem na hora.
    fn move_to(self, next: Option<Element>) {
        let now = self.at.get_value();
        if now == next {
            return;
        }
        let open = self.shown.get_untracked();
        self.hide();
        if let Some(el) = now.filter(|el| el.get_attribute("aria-describedby").as_deref() == Some(ID)) {
            let _ = el.remove_attribute("aria-describedby");
        }
        self.at.set_value(next.clone());
        let Some(el) = next else { return };
        let text = el.get_attribute("data-tip").unwrap_or_default();
        // a janela compacta é menor que a dica: lá quem a mostra é o sistema, por fora da janela
        if compact() {
            let _ = el.set_attribute("title", &text);
            return;
        }
        self.text.set(text);
        let show = move || {
            if self.at.try_get_value().flatten().is_some_and(|el| el.is_connected()) {
                let _ = self.shown.try_set(true);
            }
        };
        self.timer.set_value(set_timeout_with_handle(show, if open { Duration::ZERO } else { WAIT }).ok());
    }

    /// Quem ouve a tela recebe a dica junto com o nome da peça, a não ser que ela seja o próprio nome.
    fn describe(self) {
        let Some(el) = self.at.get_value() else { return };
        if el.get_attribute("aria-label") != el.get_attribute("data-tip") && !el.has_attribute("aria-describedby") {
            let _ = el.set_attribute("aria-describedby", ID);
        }
    }
}

/// Em cima da peça, se couber; senão, embaixo. Nunca para fora da janela.
fn place(tip: &web_sys::HtmlElement, el: &Element) -> (f64, f64) {
    let size = |v: Result<wasm_bindgen::JsValue, _>| v.ok().and_then(|v| v.as_f64()).unwrap_or_default();
    let (width, height) = (size(window().inner_width()), size(window().inner_height()));
    let (w, h) = (f64::from(tip.offset_width()), f64::from(tip.offset_height()));
    let r = el.get_bounding_client_rect();
    let left = (r.left() + r.width() / 2.0 - w / 2.0).min(width - w - GAP).max(GAP);
    let above = r.top() - h - GAP;
    let top = if above >= GAP { above } else { (r.bottom() + GAP).min(height - h - GAP) };
    (left, top)
}

#[component]
pub fn Tip() -> impl IntoView {
    let tips = Tips {
        at: StoredValue::new_local(None),
        text: RwSignal::new(String::new()),
        shown: RwSignal::new(false),
        timer: StoredValue::new(None),
    };
    let handles = [
        window_event_listener(ev::pointerover, move |e| {
            if e.pointer_type() != "touch" {
                tips.move_to(owner(e.target()));
            }
        }),
        // fora da janela ninguém mais avisa que o ponteiro foi embora
        window_event_listener(ev::pointerout, move |e| {
            if e.related_target().is_none() {
                tips.move_to(None);
            }
        }),
        // quem já apertou sabe o que é: a dica só volta quando o ponteiro sair e voltar
        window_event_listener(ev::pointerdown, move |_| tips.hide()),
        window_event_listener(ev::focusin, move |e| {
            let by_key = |el: &Element| el.matches(":focus-visible").unwrap_or(false);
            if let Some(el) = owner(e.target()).filter(by_key) {
                tips.move_to(Some(el));
                tips.describe();
            }
        }),
        window_event_listener(ev::focusout, move |_| tips.move_to(None)),
        window_event_listener(ev::keydown, move |e| {
            if e.key() == "Escape" {
                tips.hide();
            }
        }),
        window_event_listener(ev::wheel, move |_| tips.move_to(None)),
    ];
    on_cleanup(move || handles.into_iter().for_each(|handle| handle.remove()));

    let tip = NodeRef::<Div>::new();
    Effect::new(move |_| {
        if !tips.shown.get() {
            return;
        }
        let (Some(tip), Some(el)) = (tip.get(), tips.at.get_value()) else { return };
        let (left, top) = place(&tip, &el);
        let style = web_sys::HtmlElement::style(&tip);
        let _ = style.set_property("left", &format!("{left:.0}px"));
        let _ = style.set_property("top", &format!("{top:.0}px"));
    });
    view! {
        <div
            id=ID
            class="tip"
            class:tip--long=move || tips.text.with(|t| t.chars().count() > ONE_LINE)
            role="tooltip"
            hidden=move || !tips.shown.get()
            node_ref=tip
        >
            {move || tips.text.get()}
        </div>
    }
}
