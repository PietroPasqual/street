//! Casca desktop do Hit Confirm: abre a interface (Leptos/WASM) e oferece o que o navegador não tem —
//! teclado e controle lidos com o jogo em foco, e a janela compacta por cima do jogo.

pub mod backup;
pub mod keyboard;
pub mod legacy;
pub mod pads;
pub mod window;

use std::sync::Mutex;

use tauri::webview::PageLoadEvent;
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Default)]
struct Shell {
    keyboard: Mutex<keyboard::Keyboard>,
    pads: Mutex<pads::Pads>,
    compact: Mutex<window::CompactState>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[tauri::command]
fn keyboard_start(app: AppHandle, shell: State<'_, Shell>, codes: Vec<String>) -> keyboard::StartResult {
    lock(&shell.keyboard).start(&app, &codes)
}

#[tauri::command]
fn keyboard_stop(shell: State<'_, Shell>) {
    lock(&shell.keyboard).stop();
}

#[tauri::command]
fn set_compact(window: tauri::Window, shell: State<'_, Shell>, on: bool) {
    window::set_compact(&shell.compact, &window, on);
}

#[tauri::command]
fn pads_start(app: AppHandle, shell: State<'_, Shell>) {
    #[derive(serde::Serialize, Clone)]
    struct PadsEvent<'a> {
        at: f64,
        pads: &'a [pads::Pad],
    }
    lock(&shell.pads).start(move |pads| {
        let _ = app.emit("pads", PadsEvent { at: keyboard::epoch_ms(), pads });
    });
}

#[tauri::command]
fn pads_stop(shell: State<'_, Shell>) {
    lock(&shell.pads).stop();
}

/// Grava o backup na pasta Downloads (ou Documentos, ou a pasta do usuário) e devolve o caminho.
#[tauri::command(async)]
fn save_backup(app: AppHandle, date: String, contents: String) -> Result<String, String> {
    let p = app.path();
    let dir = p.download_dir().or_else(|_| p.document_dir()).or_else(|_| p.home_dir()).map_err(|e| e.to_string())?;
    backup::save(&dir, &date, &contents).map(|path| path.display().to_string())
}

/// O que a versão em Electron deixou salvo; a interface pede uma vez, na primeira abertura.
#[tauri::command(async)]
fn legacy_storage(app: AppHandle) -> sf6_core::legacy::LegacyStorage {
    match app.path().config_dir() {
        Ok(dir) => legacy::read(&legacy::electron_dir(&dir)),
        Err(_) => Default::default(),
    }
}

pub fn run() {
    tauri::Builder::default()
        .manage(Shell::default())
        // Recarregar (F5) não roda as limpezas da interface: desliga tudo aqui.
        .on_page_load(|webview, payload| {
            if payload.event() == PageLoadEvent::Started {
                let shell = webview.state::<Shell>();
                lock(&shell.keyboard).stop();
                lock(&shell.pads).stop();
                window::set_compact(&shell.compact, &webview.window(), false);
            }
        })
        .invoke_handler(tauri::generate_handler![
            legacy_storage,
            save_backup,
            keyboard_start,
            keyboard_stop,
            set_compact,
            pads_start,
            pads_stop
        ])
        .run(tauri::generate_context!())
        .expect("falha ao abrir o Hit Confirm");
}
