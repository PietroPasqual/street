//! Aviso de versão nova: no app instalado, uma consulta por dia à página de versões do GitHub.
//! Sem internet, nada acontece. O app não baixa nem instala nada sozinho.
use leptos::prelude::*;
use sf6_core::version::{LATEST_URL, UPDATE_KEY, Updates, read_latest};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

use crate::bridge;
use crate::state::{AppState, today};
use crate::storage;

pub const CURRENT: &str = env!("CARGO_PKG_VERSION");

/// A resposta do GitHub; `None` se ele não respondeu.
async fn ask() -> Option<String> {
    let answer = JsFuture::from(web_sys::window()?.fetch_with_str(LATEST_URL)).await.ok()?;
    let answer: web_sys::Response = answer.dyn_into().ok()?;
    // 404 é "nenhuma versão publicada ainda"; outro erro (limite de consultas, por exemplo) fica para a próxima
    if !answer.ok() && answer.status() != 404 {
        return None;
    }
    JsFuture::from(answer.text().ok()?).await.ok()?.as_string()
}

fn change(s: AppState, f: impl FnOnce(&mut Updates)) {
    s.updates.update(f);
    storage::set(UPDATE_KEY, &s.updates.with_untracked(Updates::save));
}

/// Consulta, se hoje ainda não consultou.
pub fn check(s: AppState) {
    if !bridge::available() || !s.updates.with_untracked(|u| u.due(today())) {
        return;
    }
    wasm_bindgen_futures::spawn_local(async move {
        let Some(body) = ask().await else { return };
        change(s, |u| {
            u.day = Some(today());
            u.latest = read_latest(&body).or(u.latest.take());
        });
        if let Some(version) = s.updates.with_untracked(|u| u.newer(CURRENT).map(str::to_owned)) {
            s.toasts.done(format!("Saiu a versão {version}"), Some("O link para baixar está no menu.".to_owned()));
        }
    });
}

pub fn turn(s: AppState, on: bool) {
    change(s, |u| u.off = !on);
    check(s);
}

pub fn open_page() {
    bridge::fire("open_releases", bridge::args(&[]));
}
