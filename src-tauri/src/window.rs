//! Janela compacta: pequena, sempre por cima do jogo, e de volta ao tamanho de antes ao sair.

use std::sync::Mutex;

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

pub const COMPACT: (f64, f64) = (620.0, 340.0);
const COMPACT_MIN: (f64, f64) = (360.0, 220.0);
const NORMAL_MIN: (f64, f64) = (720.0, 560.0);

/// O que a janela compacta precisa da janela de verdade (separado para dar para testar sem o Windows).
pub trait Frame {
    /// Posição e tamanho atuais (o da tela, se maximizada) e se está maximizada.
    fn bounds(&self) -> Option<Bounds>;
    fn maximize(&self);
    fn unmaximize(&self);
    /// Liga: tamanho e mínimo da janela compacta. Desliga: só o mínimo normal.
    fn set_compact_size(&self, on: bool);
    fn set_bounds(&self, b: Bounds);
    fn set_on_top(&self, on: bool);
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
    fn set_compact_size(&self, on: bool) {
        if on {
            let _ = self.set_min_size(Some(LogicalSize::new(COMPACT_MIN.0, COMPACT_MIN.1)));
            let _ = self.set_size(LogicalSize::new(COMPACT.0, COMPACT.1));
        } else {
            let _ = self.set_min_size(Some(LogicalSize::new(NORMAL_MIN.0, NORMAL_MIN.1)));
        }
    }
    fn set_bounds(&self, b: Bounds) {
        let _ = self.set_size(PhysicalSize::new(b.width, b.height));
        let _ = self.set_position(PhysicalPosition::new(b.x, b.y));
    }
    fn set_on_top(&self, on: bool) {
        let _ = self.set_always_on_top(on);
    }
}

/// Liga ou desliga a janela compacta.
pub fn toggle_compact(state: &Mutex<CompactState>, w: &impl Frame, on: bool) {
    let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
    if on {
        // maximizada, a janela informa o tamanho da tela: desmaximiza antes para guardar o tamanho normal
        let maximized = w.bounds().is_some_and(|b| b.maximized);
        w.unmaximize();
        if let Some(b) = w.bounds() {
            st.enter(Bounds { maximized, ..b });
        }
        w.set_compact_size(true);
        w.set_on_top(true);
    } else {
        w.set_on_top(false);
        let restore = st.leave();
        w.set_compact_size(false);
        if let Some(b) = restore {
            w.set_bounds(b);
            if b.maximized {
                w.maximize();
            }
        }
    }
}

/// Liga ou desliga a janela compacta da janela do app.
pub fn set_compact<R: Runtime>(state: &Mutex<CompactState>, w: &Window<R>, on: bool) {
    toggle_compact(state, w, on);
}
