//! Repouso: depois de 3 s sem comando, as animações contínuas param e a placa de vídeo fica toda para o jogo.
use std::time::Duration;

use leptos::leptos_dom::helpers::TimeoutHandle;
use leptos::prelude::*;

use crate::input::now;

const REST_AFTER_MS: f64 = 3000.0;

/// Marca `data-idle` no `<html>` enquanto ninguém aperta nada; o CSS pausa o que está em laço.
#[derive(Clone, Copy)]
pub struct Idle {
    last: StoredValue<f64>,
    resting: StoredValue<bool>,
    timer: StoredValue<Option<TimeoutHandle>>,
}

fn mark(resting: bool) {
    if let Some(root) = document().document_element() {
        let _ = if resting { root.set_attribute("data-idle", "") } else { root.remove_attribute("data-idle") };
    }
}

impl Idle {
    /// Começa a contar já; ao sair da tela, o relógio para e a marca sai.
    pub fn watch() -> Self {
        let idle =
            Idle { last: StoredValue::new(now()), resting: StoredValue::new(false), timer: StoredValue::new(None) };
        idle.arm(REST_AFTER_MS);
        on_cleanup(move || {
            if let Some(Some(timer)) = idle.timer.try_get_value() {
                timer.clear();
            }
            mark(false);
        });
        idle
    }

    /// Alguém apertou alguma coisa.
    pub fn wake(&self) {
        self.last.set_value(now());
        if self.resting.get_value() {
            self.resting.set_value(false);
            mark(false);
            self.arm(REST_AFTER_MS);
        }
    }

    // um relógio só: ao vencer, ele confere há quanto tempo foi o último aperto e espera só o que falta
    fn arm(&self, ms: f64) {
        let idle = *self;
        let timer = set_timeout_with_handle(
            move || {
                let Some(last) = idle.last.try_get_value() else { return };
                let quiet = now() - last;
                if quiet >= REST_AFTER_MS {
                    idle.resting.set_value(true);
                    mark(true);
                } else {
                    idle.arm(REST_AFTER_MS - quiet);
                }
            },
            Duration::from_millis(ms.max(1.0) as u64),
        );
        self.timer.set_value(timer.ok());
    }
}
