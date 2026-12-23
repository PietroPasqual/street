//! Onde e de que tamanho a janela estava quando o app fechou, para ela abrir igual.

use std::path::Path;

use sf6_core::hud::Monitor;

use crate::window::Bounds;

const FILE: &str = "janela.json";
/// O pedaço da barra que precisa aparecer para a pessoa conseguir puxar a janela, em pixels lógicos.
const GRIP: (f64, f64) = (160.0, 40.0);

pub fn load(dir: &Path) -> Option<Bounds> {
    serde_json::from_str(&std::fs::read_to_string(dir.join(FILE)).ok()?).ok()
}

/// Sem conseguir gravar, a janela só abre no tamanho padrão da próxima vez.
pub fn save(dir: &Path, b: &Bounds) {
    if let Ok(text) = serde_json::to_string(b) {
        let _ = std::fs::create_dir_all(dir);
        let _ = std::fs::write(dir.join(FILE), text);
    }
}

/// O tamanho e o lugar guardados, inteiros dentro do monitor em que a barra aparece; `None` se nenhum a mostra.
pub fn fit(b: Bounds, monitors: &[Monitor]) -> Option<Bounds> {
    let m = monitors.iter().find(|m| {
        let grip = |n: f64| (n * m.scale).round() as i64;
        let (left, top) = (i64::from(m.x), i64::from(m.y));
        let (right, bottom) = (left + i64::from(m.width), top + i64::from(m.height));
        let seen = (i64::from(b.x) + i64::from(b.width)).min(right) - i64::from(b.x).max(left);
        seen >= grip(GRIP.0) && (top..bottom).contains(&(i64::from(b.y) + grip(GRIP.1) / 2))
    })?;
    let (width, height) = (b.width.min(m.width), b.height.min(m.height));
    let slide = |v: i32, start: i32, room: u32| v.clamp(start, start.saturating_add_unsigned(room));
    Some(Bounds { x: slide(b.x, m.x, m.width - width), y: slide(b.y, m.y, m.height - height), width, height, ..b })
}
