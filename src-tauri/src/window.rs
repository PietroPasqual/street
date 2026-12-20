//! Janela compacta: pequena, sempre por cima do jogo, e de volta ao tamanho de antes ao sair.

use std::sync::Mutex;

use serde::Deserialize;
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

pub const COMPACT: (f64, f64) = (620.0, 340.0);
pub const STRIP: (f64, f64) = (720.0, 140.0);
const NORMAL_MIN: (f64, f64) = (720.0, 560.0);
/// O fundo da janela normal (o mesmo do `tauri.conf.json`).
const BACKGROUND: Color = Color(0x0f, 0x11, 0x13, 0xff);

/// Atalho global que devolve os cliques à janela compacta quando eles passam para o jogo.
pub use sf6_core::hud::RELEASE_SHORTCUT;

/// Formato da janela compacta: o cartão (placar, passos e histórico) ou a faixa (só contador e passos,
/// numa linha, para encaixar acima ou abaixo da barra de vida).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    #[default]
    Card,
    Strip,
}

impl Shape {
    pub fn size(self) -> (f64, f64) {
        match self {
            Shape::Card => COMPACT,
            Shape::Strip => STRIP,
        }
    }

    /// Menor tamanho a que a pessoa pode encolher a janela neste formato.
    pub fn min(self) -> (f64, f64) {
        match self {
            Shape::Card => (360.0, 220.0),
            Shape::Strip => (360.0, 110.0),
        }
    }
}

/// O que a janela compacta precisa da janela de verdade (separado para dar para testar sem o Windows).
pub trait Frame {
    /// Posição e tamanho atuais (o da tela, se maximizada) e se está maximizada.
    fn bounds(&self) -> Option<Bounds>;
    fn maximize(&self);
    fn unmaximize(&self);
    /// `Some`: tamanho e mínimo da janela compacta naquele formato. `None`: só o mínimo normal.
    fn set_compact_size(&self, shape: Option<Shape>);
    fn set_bounds(&self, b: Bounds);
    fn set_on_top(&self, on: bool);
    /// Fundo transparente: a interface pinta o próprio fundo, com a opacidade que a pessoa escolheu.
    fn set_see_through(&self, on: bool);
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
    fn set_compact_size(&self, shape: Option<Shape>) {
        match shape {
            Some(shape) => {
                let ((w, h), (mw, mh)) = (shape.size(), shape.min());
                let _ = self.set_min_size(Some(LogicalSize::new(mw, mh)));
                let _ = self.set_size(LogicalSize::new(w, h));
            }
            None => {
                let _ = self.set_min_size(Some(LogicalSize::new(NORMAL_MIN.0, NORMAL_MIN.1)));
            }
        }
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
}

/// Liga ou desliga a janela compacta. Ligar de novo com outro formato só troca o tamanho
/// (o tamanho normal guardado continua o de antes da primeira vez).
pub fn toggle_compact(state: &Mutex<CompactState>, w: &impl Frame, on: bool, shape: Shape) {
    let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
    if on {
        // maximizada, a janela informa o tamanho da tela: desmaximiza antes para guardar o tamanho normal
        let maximized = w.bounds().is_some_and(|b| b.maximized);
        w.unmaximize();
        if let Some(b) = w.bounds() {
            st.enter(Bounds { maximized, ..b });
        }
        w.set_compact_size(Some(shape));
        w.set_on_top(true);
        w.set_see_through(true);
    } else {
        w.set_see_through(false);
        w.set_on_top(false);
        let restore = st.leave();
        w.set_compact_size(None);
        if let Some(b) = restore {
            w.set_bounds(b);
            if b.maximized {
                w.maximize();
            }
        }
    }
}

/// Liga ou desliga a janela compacta da janela do app.
pub fn set_compact<R: Runtime>(state: &Mutex<CompactState>, w: &Window<R>, on: bool, shape: Shape) {
    toggle_compact(state, w, on, shape);
}
