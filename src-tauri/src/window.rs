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

fn bounds<R: Runtime>(w: &Window<R>) -> Option<Bounds> {
    let pos = w.outer_position().ok()?;
    let size = w.inner_size().ok()?;
    Some(Bounds {
        x: pos.x,
        y: pos.y,
        width: size.width,
        height: size.height,
        maximized: w.is_maximized().unwrap_or(false),
    })
}

/// Liga ou desliga a janela compacta.
pub fn set_compact<R: Runtime>(state: &Mutex<CompactState>, w: &Window<R>, on: bool) {
    let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
    if on {
        if let Some(b) = bounds(w) {
            st.enter(b);
        }
        let _ = w.unmaximize();
        let _ = w.set_min_size(Some(LogicalSize::new(COMPACT_MIN.0, COMPACT_MIN.1)));
        let _ = w.set_size(LogicalSize::new(COMPACT.0, COMPACT.1));
        let _ = w.set_always_on_top(true);
    } else {
        let _ = w.set_always_on_top(false);
        let restore = st.leave();
        let _ = w.set_min_size(Some(LogicalSize::new(NORMAL_MIN.0, NORMAL_MIN.1)));
        if let Some(b) = restore {
            let _ = w.set_size(PhysicalSize::new(b.width, b.height));
            let _ = w.set_position(PhysicalPosition::new(b.x, b.y));
            if b.maximized {
                let _ = w.maximize();
            }
        }
    }
}
