//! Casca desktop do Hit Confirm: abre a interface (Leptos/WASM) e oferece o que o navegador não tem —
//! teclado e controle lidos com o jogo em foco, e a janela compacta por cima do jogo.

pub mod backup;
pub mod hid;
pub mod keyboard;
pub mod legacy;
pub mod pads;
pub mod placement;
pub mod releases;
pub mod window;

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use sf6_core::hud::{Mode, Place};
use tauri::webview::PageLoadEvent;
use tauri::{AppHandle, Emitter, Manager, Runtime, State, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcut, ShortcutState};

#[derive(Default)]
struct Shell {
    keyboard: Mutex<keyboard::Keyboard>,
    pads: Mutex<pads::Pads>,
    compact: Mutex<window::CompactState>,
    /// A pessoa está arrastando a janela compacta: só esses movimentos viram o lugar salvo. É atômico porque o
    /// aviso de movimento chega no meio de `toggle_compact`, com o `compact` trancado.
    dragging: AtomicBool,
    /// O último tamanho solto da janela, e como ela está: o que se guarda para a próxima abertura.
    loose: Mutex<Option<window::Bounds>>,
    shape: Mutex<window::Shape>,
    kept: Mutex<Option<window::Bounds>>,
}

impl Shell {
    /// A janela mudou de lugar ou de tamanho: anota o tamanho solto e conta à barra se ela encheu a tela.
    fn follow<R: Runtime>(&self, window: &tauri::Window<R>) {
        if !self.compact.try_lock().is_ok_and(|c| !c.on()) {
            return;
        }
        if let Some(b) = window::loose(window) {
            *lock(&self.loose) = Some(b);
        }
        let Some(now) = window::Frame::shape(window) else { return };
        if std::mem::replace(&mut *lock(&self.shape), now) != now {
            let _ = window.emit("window:shape", now);
        }
    }

    /// Grava como a janela está, para ela abrir igual da próxima vez.
    fn keep<R: Runtime>(&self, window: &tauri::Window<R>) {
        let Ok(compact) = self.compact.try_lock() else { return };
        let window::Shape { maximized, fullscreen } = *lock(&self.shape);
        let now = compact.before().or_else(|| lock(&self.loose).map(|b| window::Bounds { maximized, fullscreen, ..b }));
        let mut kept = lock(&self.kept);
        if let Some(b) = now.filter(|b| *kept != Some(*b))
            && let Ok(dir) = window.path().app_config_dir()
        {
            placement::save(&dir, &b);
            *kept = Some(b);
        }
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[tauri::command]
fn keyboard_start(app: AppHandle, shell: State<'_, Shell>, codes: Vec<String>) -> keyboard::StartResult {
    lock(&shell.keyboard).start(&app, &codes)
}

#[tauri::command]
fn keyboard_set_codes(shell: State<'_, Shell>, codes: Vec<String>) -> keyboard::StartResult {
    lock(&shell.keyboard).set_codes(&codes)
}

#[tauri::command]
fn keyboard_stop(shell: State<'_, Shell>) {
    lock(&shell.keyboard).stop();
}

/// Liga ou desliga a janela compacta naquele modo, no lugar em que a pessoa a deixou. Sair dela devolve os cliques.
#[tauri::command]
fn set_compact(window: tauri::Window, shell: State<'_, Shell>, on: bool, mode: Option<Mode>, at: Option<Place>) {
    shell.dragging.store(false, Ordering::Relaxed);
    if !on {
        release_click_through(&window);
    }
    let loose = *lock(&shell.loose);
    window::toggle_compact(&shell.compact, &window, on, mode.unwrap_or_default(), at, loose);
}

/// Arrasta a janela compacta, que não tem barra de título; `hud:moved` conta onde ela ficou.
#[tauri::command]
fn drag_compact(window: tauri::Window, shell: State<'_, Shell>) {
    shell.dragging.store(true, Ordering::Relaxed);
    let _ = window.start_dragging();
}

/// Se a janela enche a tela, para a barra dela abrir com os botões certos.
#[tauri::command]
fn window_shape(window: tauri::Window) -> window::Shape {
    window::Frame::shape(&window).unwrap_or_default()
}

/// Um botão da barra da janela, ou o arrastar nela. A janela compacta não tem barra.
#[tauri::command]
fn window_action(window: tauri::Window, shell: State<'_, Shell>, action: window::Action) {
    if !lock(&shell.compact).on() {
        window::act(&window, action);
        shell.follow(&window);
    }
}

/// Deixa os cliques passarem para o jogo atrás da janela compacta. Só liga depois de registrar o
/// atalho que devolve os cliques: sem ele, a janela ficaria impossível de usar.
#[tauri::command]
fn set_click_through(window: tauri::Window, on: bool) -> Result<(), String> {
    if !on {
        release_click_through(&window);
        return Ok(());
    }
    let shortcuts = window
        .try_state::<GlobalShortcut<tauri::Wry>>()
        .ok_or_else(|| "O atalho global não está disponível neste sistema.".to_string())?;
    if !shortcuts.is_registered(window::RELEASE_SHORTCUT) {
        shortcuts.register(window::RELEASE_SHORTCUT).map_err(|e| {
            format!(
                "Não deu para reservar o atalho {} ({e}). Os cliques continuam na janela.",
                window::RELEASE_SHORTCUT
            )
        })?;
    }
    if let Err(e) = window.set_ignore_cursor_events(true) {
        let _ = shortcuts.unregister(window::RELEASE_SHORTCUT);
        return Err(format!("A janela não aceitou deixar os cliques passarem ({e})."));
    }
    Ok(())
}

/// Devolve os cliques à janela e solta o atalho global (que fica livre para o jogo e outros apps).
fn release_click_through<R: Runtime>(window: &tauri::Window<R>) {
    let _ = window.set_ignore_cursor_events(false);
    if let Some(shortcuts) = window.try_state::<GlobalShortcut<R>>()
        && shortcuts.is_registered(window::RELEASE_SHORTCUT)
    {
        let _ = shortcuts.unregister(window::RELEASE_SHORTCUT);
    }
}

#[tauri::command]
fn pads_start(app: AppHandle, shell: State<'_, Shell>) {
    #[derive(serde::Serialize, Clone)]
    struct PadsEvent<'a> {
        at: f64,
        pads: &'a [pads::Pad],
    }
    lock(&shell.pads).start(move |pads| {
        let _ = app.emit("pads", PadsEvent { at: keyboard::clock_ms(), pads });
    });
}

#[tauri::command]
fn pads_stop(shell: State<'_, Shell>) {
    lock(&shell.pads).stop();
}

/// A zona morta das alavancas. Só guarda o número: não acorda a leitura.
#[tauri::command]
fn pads_set_deadzone(shell: State<'_, Shell>, value: f64) {
    lock(&shell.pads).set_deadzone(value);
}

/// A pasta Downloads (ou Documentos, ou a pasta do usuário).
fn downloads(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    let p = app.path();
    p.download_dir().or_else(|_| p.document_dir()).or_else(|_| p.home_dir()).map_err(|e| e.to_string())
}

/// Grava o backup na pasta Downloads e devolve o caminho.
#[tauri::command(async)]
fn save_backup(app: AppHandle, date: String, contents: String) -> Result<String, String> {
    backup::save(&downloads(&app)?, &date, &contents).map(|path| path.display().to_string())
}

/// Grava os combos de um lutador na pasta Downloads e devolve o caminho.
#[tauri::command(async)]
fn save_combos(app: AppHandle, fighter: String, contents: String) -> Result<String, String> {
    backup::save_combos(&downloads(&app)?, &fighter, &contents).map(|path| path.display().to_string())
}

/// Abre um vídeo do YouTube no navegador da pessoa. O endereço é montado aqui, a partir do id.
#[tauri::command(async)]
fn open_video(id: String, at: Option<u32>) -> Result<(), String> {
    releases::open_video(&id, at)
}

/// Abre a página de downloads no navegador da pessoa.
#[tauri::command(async)]
fn open_releases() -> Result<(), String> {
    releases::open()
}

/// O que a versão em Electron deixou salvo; a interface pede uma vez, na primeira abertura.
#[tauri::command(async)]
fn legacy_storage(app: AppHandle) -> sf6_core::legacy::LegacyStorage {
    match app.path().config_dir() {
        Ok(dir) => legacy::read(&legacy::electron_dir(&dir)),
        Err(_) => Default::default(),
    }
}

/// O plugin do atalho global entra depois de o app abrir: se o sistema não deixar registrar atalhos
/// (algumas sessões Wayland, por exemplo), o app abre mesmo assim, só sem "cliques passam".
fn add_shortcut_plugin(app: &AppHandle) {
    let plugin = tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, _shortcut, event| {
            if event.state != ShortcutState::Pressed {
                return;
            }
            // fora da thread do atalho: soltar o atalho espera a thread principal
            let app = app.clone();
            std::thread::spawn(move || {
                if let Some(main) = app.get_webview_window("main") {
                    release_click_through(&main.as_ref().window());
                }
                let _ = app.emit("hud:click-through", false);
            });
        })
        .build();
    if let Err(e) = app.plugin(plugin) {
        eprintln!("atalho global indisponível: {e}");
    }
}

pub fn run() {
    tauri::Builder::default()
        .manage(Shell::default())
        .setup(|app| {
            add_shortcut_plugin(app.handle());
            if let Some(main) = app.get_webview_window("main").map(|w| w.as_ref().window()) {
                let saved = app.path().app_config_dir().ok().and_then(|dir| placement::load(&dir));
                let shell = app.state::<Shell>();
                *lock(&shell.loose) = window::open(&main, saved);
                shell.follow(&main);
            }
            Ok(())
        })
        // Recarregar (F5) não roda as limpezas da interface: desliga tudo aqui.
        .on_page_load(|webview, payload| {
            if payload.event() == PageLoadEvent::Started {
                let shell = webview.state::<Shell>();
                lock(&shell.keyboard).stop();
                lock(&shell.pads).stop();
                let window = webview.window();
                release_click_through(&window);
                shell.dragging.store(false, Ordering::Relaxed);
                window::toggle_compact(&shell.compact, &window, false, Mode::Train, None, None);
            }
        })
        .on_window_event(|window, event| {
            let shell = window.state::<Shell>();
            match event {
                WindowEvent::Moved(p) if shell.dragging.load(Ordering::Relaxed) => {
                    let _ = window.emit("hud:moved", Place { x: p.x, y: p.y });
                }
                WindowEvent::Moved(_) | WindowEvent::Resized(_) => shell.follow(window),
                WindowEvent::Focused(false) | WindowEvent::CloseRequested { .. } => shell.keep(window),
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            legacy_storage,
            save_backup,
            save_combos,
            keyboard_start,
            keyboard_set_codes,
            keyboard_stop,
            set_compact,
            drag_compact,
            window_shape,
            window_action,
            set_click_through,
            pads_start,
            pads_stop,
            pads_set_deadzone,
            open_releases,
            open_video
        ])
        .run(tauri::generate_context!())
        .expect("falha ao abrir o Hit Confirm");
}
