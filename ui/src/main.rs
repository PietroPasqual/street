//! Interface do SF6 Guia em Rust: mesmas telas, mesmo HTML e mesmo CSS da versão anterior.
mod app;
mod bridge;
mod components;
mod input;
mod pages;
mod state;
mod storage;

use wasm_bindgen::JsCast;

fn main() {
    console_error_panic_hook::set_once();
    let root = leptos::prelude::document().get_element_by_id("root").expect("#root no index.html");
    leptos::mount::mount_to(root.unchecked_into(), app::App).forget();
}
