use std::time::Duration;

use leptos::prelude::*;

use crate::components::icon::{Icon, IconName, Tick};

/// Quanto tempo cada aviso fica; a animação de saída (signature.css) cabe no fim deste tempo.
const STAY: Duration = Duration::from_millis(3600);
/// Com mais que isso, os mais antigos saem antes da hora.
const MAX: usize = 3;

#[derive(Clone, PartialEq)]
struct Toast {
    id: u32,
    text: String,
    /// Uma linha a mais, como o comando que foi copiado.
    detail: Option<String>,
    failed: bool,
}

/// Avisos do que a pessoa acabou de fazer. Somem sozinhos e não pedem resposta: o que precisa de botão
/// (como desfazer a calibração) continua no próprio lugar.
#[derive(Clone, Copy)]
pub struct Toasts {
    list: RwSignal<Vec<Toast>>,
    next: StoredValue<u32>,
}

impl Default for Toasts {
    fn default() -> Self {
        Toasts { list: RwSignal::new(Vec::new()), next: StoredValue::new(0) }
    }
}

impl Toasts {
    pub fn done(&self, text: impl Into<String>, detail: Option<String>) {
        self.push(text.into(), detail, false);
    }

    pub fn failed(&self, text: impl Into<String>) {
        self.push(text.into(), None, true);
    }

    fn push(&self, text: String, detail: Option<String>, failed: bool) {
        let list = self.list;
        let id = self.next.get_value();
        self.next.set_value(id.wrapping_add(1));
        list.update(|l| {
            // repetir a mesma ação renova o aviso em vez de empilhar outro igual
            l.retain(|t| (&t.text, &t.detail) != (&text, &detail));
            l.push(Toast { id, text, detail, failed });
            let extra = l.len().saturating_sub(MAX);
            l.drain(..extra);
        });
        set_timeout(
            move || {
                let _ = list.try_update(|l| l.retain(|t| t.id != id));
            },
            STAY,
        );
    }
}

/// Pilha no canto de baixo: o mais novo na frente, os outros atrás dele; o ponteiro por cima abre a pilha.
#[component]
pub fn ToastStack(toasts: Toasts) -> impl IntoView {
    let list = toasts.list;
    let depth = move |id: u32| list.with(|l| l.iter().rev().position(|t| t.id == id).unwrap_or(0));
    view! {
        // sem role="status": no Treino, o estado da tentativa é a única região com esse papel
        <div class="toasts" aria-live="polite">
            <For each=move || list.get() key=|t| t.id let:t>
                <p class="toast" class:toast--failed=t.failed style=move || format!("--n: {};", depth(t.id))>
                    {if t.failed { view! { <Icon name=IconName::Warning /> }.into_any() } else { view! { <Tick /> }.into_any() }}
                    <span class="toast__text">{t.text.clone()}</span>
                    {t.detail.clone().map(|d| view! { <span class="toast__detail">{d}</span> })}
                </p>
            </For>
        </div>
    }
}
