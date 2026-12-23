//! Leitura global do teclado: só durante o Treino, só as teclas calibradas.
//!
//! Windows: gancho WH_KEYBOARD_LL próprio, com o scan code virando o `KeyboardEvent.code` da posição
//! física (como o navegador). Linux e macOS: rdev. Os dois mandam `(código, desceu, hora)` por um
//! canal; uma thread filtra e emite `keyboard:key` para a interface.

use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Runtime};

/// Ms desde a primeira leitura, num relógio que só anda para a frente: acertar a hora do Windows no meio do treino não
/// mexe nele. A interface acha a diferença para o `performance.now()` dela (`sf6_core::clock`).
pub fn clock_ms() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64() * 1000.0
}

/// Deixa passar só as teclas calibradas e tira a repetição automática.
#[derive(Debug, Default)]
pub struct Filter {
    allowed: HashSet<String>,
    held: HashSet<String>,
}

impl Filter {
    pub fn set_allowed(&mut self, codes: &[String]) {
        self.allowed = codes.iter().cloned().collect();
        self.held.retain(|c| self.allowed.contains(c));
    }

    pub fn clear(&mut self) {
        self.allowed.clear();
        self.held.clear();
    }

    pub fn accept(&mut self, code: &str, down: bool) -> bool {
        if !self.allowed.contains(code) || down == self.held.contains(code) {
            return false;
        }
        if down {
            self.held.insert(code.to_owned());
        } else {
            self.held.remove(code);
        }
        true
    }
}

/// O código da tecla vem pronto da tabela no Windows: o gancho não pode perder tempo pedindo memória.
pub type Raw = (Cow<'static, str>, bool, f64);

#[derive(Serialize, Clone)]
struct KeyEvent {
    code: Cow<'static, str>,
    down: bool,
    at: f64,
}

#[derive(Serialize)]
pub struct StartResult {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// A hora da resposta em [`clock_ms`]: a primeira medida da diferença entre os relógios.
    pub at: f64,
}

impl StartResult {
    fn of(result: Result<(), String>) -> Self {
        StartResult { ok: result.is_ok(), error: result.err(), at: clock_ms() }
    }
}

/// Estado do leitor global.
#[derive(Default)]
pub struct Keyboard {
    filter: Arc<Mutex<Filter>>,
    tx: Option<Sender<Raw>>,
    backend: Option<backend::Handle>,
}

impl Keyboard {
    pub fn start<R: Runtime>(&mut self, app: &AppHandle<R>, codes: &[String]) -> StartResult {
        if !sf6_core::bridge::valid_codes(codes) {
            return StartResult::of(Err("teclas inválidas".into()));
        }
        self.filter.lock().unwrap_or_else(|e| e.into_inner()).set_allowed(codes);
        let tx = self.tx.get_or_insert_with(|| {
            let (tx, rx) = channel::<Raw>();
            spawn_forwarder(app.clone(), self.filter.clone(), rx);
            tx
        });
        if self.backend.is_none() {
            match backend::start(tx.clone()) {
                Ok(h) => self.backend = Some(h),
                Err(e) => {
                    self.filter.lock().unwrap_or_else(|e| e.into_inner()).clear();
                    return StartResult::of(Err(e));
                }
            }
        }
        StartResult::of(Ok(()))
    }

    /// Atualiza as teclas permitidas sem reiniciar o gancho de teclado do sistema.
    pub fn set_codes(&mut self, codes: &[String]) -> StartResult {
        if !sf6_core::bridge::valid_codes(codes) {
            return StartResult::of(Err("teclas inválidas".into()));
        }
        self.filter.lock().unwrap_or_else(|e| e.into_inner()).set_allowed(codes);
        StartResult::of(Ok(()))
    }

    pub fn stop(&mut self) {
        self.filter.lock().unwrap_or_else(|e| e.into_inner()).clear();
        if let Some(h) = self.backend.take() {
            // no Windows o gancho sai de verdade; com rdev a escuta continua, mas o filtro vazio não deixa nada passar
            if let Some(kept) = h.stop() {
                self.backend = Some(kept);
            }
        }
    }
}

fn spawn_forwarder<R: Runtime>(app: AppHandle<R>, filter: Arc<Mutex<Filter>>, rx: Receiver<Raw>) {
    std::thread::spawn(move || {
        for (code, down, at) in rx {
            let pass = filter.lock().unwrap_or_else(|e| e.into_inner()).accept(&code, down);
            if pass {
                let _ = app.emit("keyboard:key", KeyEvent { code, down, at });
            }
        }
    });
}

#[cfg(not(windows))]
mod backend {
    use std::sync::mpsc::{Sender, channel};
    use std::time::Duration;

    use super::Raw;

    /// O rdev não sabe parar: a escuta fica ligada até o app fechar, com o filtro decidindo o que passa.
    pub struct Handle;

    impl Handle {
        pub fn stop(self) -> Option<Handle> {
            Some(self)
        }
    }

    pub fn start(tx: Sender<Raw>) -> Result<Handle, String> {
        let (err_tx, err_rx) = channel::<String>();
        std::thread::spawn(move || {
            let r = rdev::listen(move |e| {
                let (key, down) = match e.event_type {
                    rdev::EventType::KeyPress(k) => (k, true),
                    rdev::EventType::KeyRelease(k) => (k, false),
                    _ => return,
                };
                if let Some(code) = sf6_core::keymap::dom_code(&format!("{key:?}")) {
                    let _ = tx.send((code.into(), down, super::clock_ms()));
                }
            });
            if let Err(e) = r {
                let _ = err_tx.send(format!("{e:?}"));
            }
        });
        // a escuta só volta se falhar; sem notícia em pouco tempo, está rodando
        match err_rx.recv_timeout(Duration::from_millis(300)) {
            Ok(e) => Err(format!("leitor de teclado indisponível: {e}")),
            Err(_) => Ok(Handle),
        }
    }
}

#[cfg(windows)]
mod backend {
    use std::cell::RefCell;
    use std::sync::mpsc::{Sender, channel};
    use std::thread::JoinHandle;

    use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, GetMessageW, HC_ACTION, KBDLLHOOKSTRUCT, LLKHF_EXTENDED, MSG, PM_NOREMOVE, PeekMessageW,
        PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_QUIT,
        WM_SYSKEYDOWN, WM_SYSKEYUP,
    };

    use super::Raw;

    thread_local! {
        /// Para onde o gancho manda as teclas (ele é uma função solta, sem contexto). O Windows o chama na mesma thread
        /// que o instalou: não há trava para esperar, e um gancho demorado é desligado sem aviso.
        static SINK: RefCell<Option<Sender<Raw>>> = const { RefCell::new(None) };
    }

    pub struct Handle {
        thread_id: u32,
        thread: JoinHandle<()>,
    }

    impl Handle {
        pub fn stop(self) -> Option<Handle> {
            // SAFETY: a thread é nossa e já tem fila de mensagens
            let told = unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0) } != 0;
            // espera o gancho sair: ligar de novo logo em seguida deixaria dois ao mesmo tempo
            if told {
                let _ = self.thread.join();
            }
            None
        }
    }

    unsafe extern "system" fn hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code == HC_ACTION as i32 {
            let at = super::clock_ms();
            let msg = wparam as u32;
            let down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
            let up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
            if down || up {
                // SAFETY: com HC_ACTION, lparam aponta para um KBDLLHOOKSTRUCT válido durante a chamada
                let k = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
                let extended = k.flags & LLKHF_EXTENDED != 0;
                if let Some(dom) = sf6_core::keymap::dom_code_from_scancode(k.scanCode, extended) {
                    SINK.with_borrow(|sink| {
                        if let Some(tx) = sink {
                            let _ = tx.send((dom.into(), down, at));
                        }
                    });
                }
            }
        }
        // nunca engole a tecla: o jogo recebe tudo normalmente
        unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
    }

    pub fn start(tx: Sender<Raw>) -> Result<Handle, String> {
        let (ready_tx, ready_rx) = channel::<Result<u32, String>>();
        let thread = std::thread::spawn(move || unsafe {
            SINK.set(Some(tx));
            let id = GetCurrentThreadId();
            // olhar a fila já a cria: sem ela, um pedido de parada que chegasse cedo se perderia
            let mut msg: MSG = std::mem::zeroed();
            PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_NOREMOVE);
            let h = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook), GetModuleHandleW(std::ptr::null()), 0);
            if h.is_null() {
                let _ = ready_tx.send(Err("não foi possível ligar o leitor de teclado".into()));
                return;
            }
            let _ = ready_tx.send(Ok(id));
            // o gancho só é chamado enquanto esta thread processa mensagens
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {}
            UnhookWindowsHookEx(h);
        });
        match ready_rx.recv() {
            Ok(Ok(thread_id)) => Ok(Handle { thread_id, thread }),
            Ok(Err(e)) => Err(e),
            Err(_) => Err("leitor de teclado parou".into()),
        }
    }
}
