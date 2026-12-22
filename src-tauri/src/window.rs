//! Janela compacta: pequena, sempre por cima do jogo, e de volta ao tamanho de antes ao sair.

use std::sync::Mutex;

use sf6_core::hud::{Mode, Monitor, Place, place};
use tauri::window::Color;
use tauri::{LogicalSize, PhysicalPosition, PhysicalSize, Runtime, Window};

/// Posição e tamanho da janela (pixels físicos), e se estava maximizada.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
}

/// Guarda o tamanho normal ao entrar na janela compacta, para restaurar ao sair.
#[derive(Debug, Default)]
pub struct CompactState {
    saved: Option<Bounds>,
}

impl CompactState {
    /// Entrar de novo (já compacta) não troca o tamanho guardado.
    pub fn enter(&mut self, current: Bounds) {
        if self.saved.is_none() {
            self.saved = Some(current);
        }
    }

    /// O tamanho a restaurar, se a janela estava compacta.
    pub fn leave(&mut self) -> Option<Bounds> {
        self.saved.take()
    }
}

const NORMAL_MIN: (f64, f64) = (720.0, 560.0);
/// O fundo da janela normal (o mesmo do `tauri.conf.json`).
const BACKGROUND: Color = Color(0x08, 0x0a, 0x0f, 0xff);

/// Atalho global que devolve os cliques à janela compacta quando eles passam para o jogo.
pub use sf6_core::hud::RELEASE_SHORTCUT;

/// O que a janela compacta precisa da janela de verdade (separado para dar para testar sem o Windows).
pub trait Frame {
    /// Posição e tamanho atuais (o da tela, se maximizada) e se está maximizada.
    fn bounds(&self) -> Option<Bounds>;
    fn maximize(&self);
    fn unmaximize(&self);
    /// `Some`: o tamanho da janela compacta naquele modo, fixo. `None`: só o mínimo normal.
    fn set_compact_size(&self, mode: Option<Mode>);
    fn set_place(&self, at: Place);
    /// Os monitores ligados e qual deles é o da janela.
    fn monitors(&self) -> (Vec<Monitor>, usize);
    fn set_bounds(&self, b: Bounds);
    fn set_on_top(&self, on: bool);
    /// Fundo transparente: a interface pinta o próprio fundo, com a opacidade que a pessoa escolheu.
    fn set_see_through(&self, on: bool);
    /// Sem barra de título, sem sombra e sem borda para esticar; clicar nela não tira o foco do jogo.
    fn set_overlay(&self, on: bool);
}

fn monitor(m: &tauri::window::Monitor) -> Monitor {
    let area = m.work_area();
    Monitor {
        x: area.position.x,
        y: area.position.y,
        width: area.size.width,
        height: area.size.height,
        scale: m.scale_factor(),
    }
}

impl<R: Runtime> Frame for Window<R> {
    fn bounds(&self) -> Option<Bounds> {
        let pos = self.outer_position().ok()?;
        let size = self.inner_size().ok()?;
        Some(Bounds {
            x: pos.x,
            y: pos.y,
            width: size.width,
            height: size.height,
            maximized: self.is_maximized().unwrap_or(false),
        })
    }
    fn maximize(&self) {
        let _ = Window::maximize(self);
    }
    fn unmaximize(&self) {
        let _ = Window::unmaximize(self);
    }
    fn set_compact_size(&self, mode: Option<Mode>) {
        match mode {
            Some(mode) => {
                let (w, h) = mode.size();
                let size = LogicalSize::new(f64::from(w), f64::from(h));
                let _ = self.set_min_size(Some(size));
                let _ = self.set_size(size);
            }
            None => {
                let _ = self.set_min_size(Some(LogicalSize::new(NORMAL_MIN.0, NORMAL_MIN.1)));
            }
        }
    }
    fn set_place(&self, at: Place) {
        let _ = self.set_position(PhysicalPosition::new(at.x, at.y));
    }
    fn monitors(&self) -> (Vec<Monitor>, usize) {
        let all: Vec<Monitor> = self.available_monitors().unwrap_or_default().iter().map(monitor).collect();
        let here = self.current_monitor().ok().flatten().map(|m| monitor(&m));
        let current = all.iter().position(|m| Some(*m) == here).unwrap_or(0);
        (all, current)
    }
    fn set_bounds(&self, b: Bounds) {
        let _ = self.set_position(PhysicalPosition::new(b.x, b.y));
        let _ = self.set_size(PhysicalSize::new(b.width, b.height));
    }
    fn set_on_top(&self, on: bool) {
        let _ = self.set_always_on_top(on);
    }
    fn set_see_through(&self, on: bool) {
        let color = if on { Color(0, 0, 0, 0) } else { BACKGROUND };
        let _ = self.set_background_color(Some(color));
        for webview in self.webviews() {
            let _ = webview.set_background_color(Some(color));
        }
    }
    fn set_overlay(&self, on: bool) {
        let _ = self.set_decorations(!on);
        let _ = self.set_shadow(!on);
        let _ = self.set_resizable(!on);
        let _ = self.set_focusable(!on);
    }
}

/// Liga ou desliga a janela compacta. Ligar de novo com outro modo só troca o tamanho e o lugar
/// (o tamanho normal guardado continua o de antes da primeira vez). `at` é onde a pessoa a deixou naquele modo.
pub fn toggle_compact(state: &Mutex<CompactState>, w: &impl Frame, on: bool, mode: Mode, at: Option<Place>) {
    let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
    if on {
        // maximizada, a janela informa o tamanho da tela: desmaximiza antes para guardar o tamanho normal
        let maximized = w.bounds().is_some_and(|b| b.maximized);
        if maximized {
            w.unmaximize();
        }
        if let Some(b) = w.bounds() {
            st.enter(Bounds { maximized, ..b });
        }
        let (monitors, current) = w.monitors();
        w.set_overlay(true);
        // primeiro o lugar: o tamanho segue a escala do monitor em que ela cair
        if let Some(at) = place(at, mode, &monitors, current) {
            w.set_place(at);
        }
        w.set_compact_size(Some(mode));
        w.set_on_top(true);
        w.set_see_through(true);
    } else if let Some(b) = st.leave() {
        w.set_see_through(false);
        w.set_on_top(false);
        w.set_overlay(false);
        w.set_compact_size(None);
        w.set_bounds(b);
        if b.maximized {
            w.maximize();
        }
    }
}
