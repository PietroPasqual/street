//! Interface do Hit Confirm em Rust (Leptos), com o visual em `ui/styles`.
mod app;
mod arcade_audio;
mod bridge;
mod components;
mod idle;
mod input;
mod pages;
mod state;
mod storage;
mod update;

use sf6_core::input::bindings::BINDINGS_KEY;
use sf6_core::progress::PROGRESS_KEY;
use wasm_bindgen::{JsCast, JsValue};

/// Marca de que o que a versão em Electron salvou já foi trazido (ou não havia nada).
const IMPORTED_KEY: &str = "sf6guia:importado";

fn mount() {
    let root = leptos::prelude::document().get_element_by_id("root").expect("#root no index.html");
    leptos::mount::mount_to(root.unchecked_into(), app::App).forget();
}

/// Na primeira abertura do app desktop, traz o progresso e a calibração da versão em Electron,
/// que ficaram em outra pasta. Só preenche o que o app novo ainda não tem.
async fn import_legacy() {
    let Ok(v) = bridge::invoke("legacy_storage", JsValue::UNDEFINED).await else { return };
    for (field, key) in [("progress", PROGRESS_KEY), ("bindings", BINDINGS_KEY)] {
        let old = js_sys::Reflect::get(&v, &field.into()).ok().and_then(|x| x.as_string());
        if let Some(old) = old
            && storage::get(key).is_none()
        {
            storage::set(key, &old);
        }
    }
    storage::set(IMPORTED_KEY, "1");
}

fn main() {
    console_error_panic_hook::set_once();
    if bridge::available() && storage::get(IMPORTED_KEY).is_none() {
        wasm_bindgen_futures::spawn_local(async {
            import_legacy().await;
            mount();
        });
    } else {
        mount();
    }
}
