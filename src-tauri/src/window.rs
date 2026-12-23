//! A janela do app. Ela não tem a barra do sistema: a interface desenha a dela e pede aqui o que cada botão faz.
//! A janela compacta é a mesma, pequena e sempre por cima do jogo, e volta a ser o que era ao sair.

use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use sf6_core::hud::{Mode, Monitor, Place, place};
use tauri::window::Color;
use tauri::{LogicalSize, PhysicalPosition, PhysicalSize, Runtime, Window};

use crate::placement;

/// Posição e tamanho da janela (pixels físicos), e se ela enchia a tela.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
    pub fullscreen: bool,
}

/// Como a janela está: é o que decide os botões da barra.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Shape {
    pub maximized: bool,
    pub fullscreen: bool,
}

/// O que a barra da janela pede.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Drag,
    Minimize,
    /// Maximiza ou volta ao tamanho solto; em tela cheia, sai dela.
    Maximize,
    Fullscreen,
    Close,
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

    pub fn on(&self) -> bool {
        self.saved.is_some()
    }

    /// Como a janela estava antes de ficar compacta.
    pub fn before(&self) -> Option<Bounds> {
        self.saved
    }
}

/// 560 para as telas e 40 para a barra da janela (`--titlebar` em `ui/styles/tokens.css`).
const NORMAL_MIN: (f64, f64) = (720.0, 600.0);
/// O fundo da janela normal (o mesmo do `tauri.conf.json`).
const BACKGROUND: Color = Color(0x08, 0x0a, 0x0f, 0xff);

/// Atalho global que devolve os cliques à janela compacta quando eles passam para o jogo.
pub use sf6_core::hud::RELEASE_SHORTCUT;

/// O que o app precisa da janela de verdade (separado para dar para testar sem o Windows).
pub trait Frame {
    /// Posição e tamanho atuais: o da tela, se a janela a enche.
    fn bounds(&self) -> Option<Bounds>;
    /// `None` com a janela minimizada: aí o sistema esquece se ela estava maximizada.
    fn shape(&self) -> Option<Shape>;
    fn show(&self);
    fn drag(&self);
    fn minimize(&self);
    fn close(&self);
    fn maximize(&self);
    fn unmaximize(&self);
    fn set_fullscreen(&self, on: bool);
    /// `Some`: o tamanho da janela compacta naquele modo, fixo. `None`: só o mínimo normal.
    fn set_compact_size(&self, mode: Option<Mode>);
    fn set_place(&self, at: Place);
    /// Os monitores ligados e qual deles é o da janela.
    fn monitors(&self) -> (Vec<Monitor>, usize);
    fn set_bounds(&self, b: Bounds);
    fn set_on_top(&self, on: bool);
    /// Fundo transparente: a interface pinta o próprio fundo, com a opacidade que a pessoa escolheu.
    fn set_see_through(&self, on: bool);
    /// Sem sombra e sem borda para esticar; clicar nela não tira o foco do jogo.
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
        let shape = self.shape().unwrap_or_default();
        Some(Bounds {
            x: pos.x,
            y: pos.y,
            width: size.width,
            height: size.height,
            maximized: shape.maximized,
            fullscreen: shape.fullscreen,
        })
    }
    fn shape(&self) -> Option<Shape> {
        (!self.is_minimized().unwrap_or(false)).then(|| Shape {
            maximized: self.is_maximized().unwrap_or(false),
            fullscreen: self.is_fullscreen().unwrap_or(false),
        })
    }
    fn show(&self) {
        let _ = Window::show(self);
        let _ = self.set_focus();
    }
    fn drag(&self) {
        let _ = self.start_dragging();
    }
    fn minimize(&self) {
        let _ = Window::minimize(self);
    }
    fn close(&self) {
        let _ = Window::close(self);
    }
    fn maximize(&self) {
        let _ = Window::maximize(self);
    }
    fn unmaximize(&self) {
        let _ = Window::unmaximize(self);
    }
    fn set_fullscreen(&self, on: bool) {
        // no Windows, a faixa de esticar a janela ficaria por cima do topo da tela e comeria os cliques
        #[cfg(windows)]
        let _ = self.set_resizable(!on);
        let _ = Window::set_fullscreen(self, on);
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
        let _ = self.set_shadow(!on);
        // no Linux, uma janela que não estica também não aceita o tamanho pedido pelo app
        #[cfg(not(target_os = "linux"))]
        let _ = self.set_resizable(!on);
        let _ = self.set_focusable(!on);
    }
}

/// Faz o que a barra da janela pediu.
pub fn act(w: &impl Frame, action: Action) {
    let now = w.shape().unwrap_or_default();
    match action {
        Action::Drag if now.fullscreen => {}
        Action::Drag => w.drag(),
        Action::Minimize => w.minimize(),
        Action::Maximize if now.fullscreen => w.set_fullscreen(false),
        Action::Maximize if now.maximized => w.unmaximize(),
        Action::Maximize => w.maximize(),
        Action::Fullscreen => w.set_fullscreen(!now.fullscreen),
        Action::Close => w.close(),
    }
}

/// Abre a janela como a pessoa a deixou; na primeira vez, enchendo a tela. Devolve o tamanho solto dela.
pub fn open(w: &impl Frame, saved: Option<Bounds>) -> Option<Bounds> {
    let (monitors, _) = w.monitors();
    let first = w.bounds().map(|b| Bounds { maximized: true, ..b });
    let want = saved.or(first).unwrap_or(Bounds { maximized: true, ..Bounds::default() });
    let loose = placement::fit(want, &monitors).or_else(|| first.and_then(|b| placement::fit(b, &monitors)));
    if let Some(b) = loose {
        w.set_bounds(b);
    }
    if want.maximized {
        w.maximize();
    }
    // a tela cheia vem depois de aparecer: antes disso, mostrar a janela maximizada desfaria o tamanho dela
    w.show();
    if want.fullscreen {
        w.set_fullscreen(true);
    }
    loose.map(|b| Bounds { maximized: false, fullscreen: false, ..b })
}

/// O tamanho da janela, se ela está solta na tela: nem enchendo, nem minimizada.
pub fn loose(w: &impl Frame) -> Option<Bounds> {
    let b = w.shape().filter(|s| *s == Shape::default()).and_then(|_| w.bounds())?;
    let (monitors, _) = w.monitors();
    // ao maximizar, o Windows avisa que a janela mudou de lugar antes de dizer que ela está maximizada
    let fills = monitors.iter().any(|m| b.width >= m.width && b.height >= m.height);
    (!fills && placement::fit(b, &monitors).is_some()).then_some(b)
}

/// Liga ou desliga a janela compacta. Ligar de novo com outro modo só troca o tamanho e o lugar
/// (o tamanho normal guardado continua o de antes da primeira vez). `at` é onde a pessoa a deixou naquele modo, e
/// `loose` é o tamanho solto conhecido, para quando a janela enche a tela.
pub fn toggle_compact(
    state: &Mutex<CompactState>,
    w: &impl Frame,
    on: bool,
    mode: Mode,
    at: Option<Place>,
    loose: Option<Bounds>,
) {
    let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
    if on {
        // enchendo a tela, a janela informa o tamanho da tela, e no Linux continua informando logo depois de sair
        let Shape { maximized, fullscreen } = w.shape().unwrap_or_default();
        if fullscreen {
            w.set_fullscreen(false);
        }
        if maximized {
            w.unmaximize();
        }
        if let Some(b) = loose.filter(|_| maximized || fullscreen).or_else(|| w.bounds()) {
            st.enter(Bounds { maximized, fullscreen, ..b });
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
        if b.fullscreen {
            w.set_fullscreen(true);
        }
    }
}
