//! Zona morta das alavancas e o teste de drift: quanto a alavanca se mexe sozinha.
use serde_json::{Value, json};

use super::bindings::{Binding, Bindings, CONTROLS};

pub const DEADZONE_KEY: &str = "hitconfirm:zona-morta";
/// Metade do curso, onde o Treino sempre leu as direções.
pub const DEADZONE_DEFAULT: f64 = 0.5;
pub const DEADZONE_MIN: f64 = 0.05;
pub const DEADZONE_MAX: f64 = 0.8;
pub const DEADZONE_STEP: f64 = 0.05;
/// Quanto tempo a alavanca fica solta no teste.
pub const DRIFT_MS: u64 = 4000;
/// Abaixo disso é o ruído normal de uma alavanca boa.
const NOISE: f64 = 0.08;
/// Um vaivém maior que este no teste é a mão da pessoa, não drift.
const TOUCHED: f64 = 0.3;

/// O valor no passo de 5% mais próximo, dentro dos limites; o que não é número volta ao padrão.
pub fn clamp_deadzone(v: f64) -> f64 {
    if !v.is_finite() {
        return DEADZONE_DEFAULT;
    }
    let steps = (v.clamp(DEADZONE_MIN, DEADZONE_MAX) / DEADZONE_STEP).round();
    (steps * DEADZONE_STEP * 100.0).round() / 100.0
}

pub fn load_deadzone(raw: Option<&str>) -> f64 {
    let data = raw.and_then(|r| serde_json::from_str::<Value>(r).ok());
    data.and_then(|d| d.get("deadzone")?.as_f64()).map_or(DEADZONE_DEFAULT, clamp_deadzone)
}

pub fn save_deadzone(v: f64) -> String {
    json!({ "deadzone": clamp_deadzone(v) }).to_string()
}

/// Zera cada alavanca (os eixos 0-1 e 2-3) enquanto a inclinação dela não passa da zona morta.
/// Olha a alavanca inteira, e não eixo por eixo, para a diagonal não ficar mais dura que as retas.
pub fn apply_deadzone(axes: &mut [f64], zone: f64) {
    let sticks = axes.len().min(4);
    for stick in axes[..sticks].chunks_mut(2) {
        if tilt(stick) < zone {
            stick.fill(0.0);
        }
    }
}

fn tilt(stick: &[f64]) -> f64 {
    stick.iter().map(|v| v * v).sum::<f64>().sqrt().min(1.0)
}

/// O teste em andamento: a menor e a maior inclinação de cada alavanca, sem zona morta nenhuma.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DriftTest {
    sticks: [Option<(f64, f64)>; 2],
    /// Alavancas que não movem nada no Treino: gastas ou não, não atrapalham.
    unused: [bool; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Drift {
    /// Nenhum controle com alavanca mandou nada.
    Silent,
    /// Alguém mexeu na alavanca durante o teste.
    Touched,
    /// A maior inclinação com a alavanca solta, e a zona morta que a cobre com folga.
    Measured { tilt: f64, suggested: f64 },
}

impl DriftTest {
    /// Só com as alavancas ligadas a algum controle; sem nenhuma, mede as duas.
    pub fn of(bindings: &Bindings) -> DriftTest {
        let mut used = [false; 2];
        for binding in CONTROLS.iter().flat_map(|&c| bindings.get(c)) {
            if let Binding::Axis { axis, .. } = binding
                && let Some(stick) = used.get_mut(*axis as usize / 2)
            {
                *stick = true;
            }
        }
        let unused = if used == [false; 2] { used } else { used.map(|u| !u) };
        DriftTest { unused, ..DriftTest::default() }
    }

    pub fn add(&mut self, axes: &[f64]) {
        let sticks = self.sticks.iter_mut().zip(self.unused).zip(axes.as_chunks::<2>().0);
        for ((seen, _), stick) in sticks.filter(|((_, unused), _)| !unused) {
            let now = tilt(stick);
            let (low, high) = seen.unwrap_or((now, now));
            *seen = Some((low.min(now), high.max(now)));
        }
    }

    pub fn result(&self) -> Drift {
        let seen: Vec<(f64, f64)> = self.sticks.iter().flatten().copied().collect();
        if seen.is_empty() {
            return Drift::Silent;
        }
        if seen.iter().any(|(low, high)| high - low > TOUCHED) {
            return Drift::Touched;
        }
        let tilt = seen.iter().map(|s| s.1).fold(0.0, f64::max);
        let steps = ((tilt + DEADZONE_STEP / 2.0) / DEADZONE_STEP).ceil();
        Drift::Measured { tilt, suggested: clamp_deadzone((steps * DEADZONE_STEP).max(0.1)) }
    }
}

pub fn percent(v: f64) -> String {
    format!("{}%", (v * 100.0).round())
}

impl Drift {
    /// O resultado em palavras, para quem está com esta zona morta.
    pub fn words(self, zone: f64) -> String {
        match self {
            Drift::Silent => {
                "Nenhuma alavanca respondeu. Ligue o controle, aperte um botão dele e teste de novo.".into()
            }
            Drift::Touched => "A alavanca foi mexida durante o teste. Solte o controle e teste de novo.".into(),
            Drift::Measured { tilt, .. } if tilt < NOISE => {
                format!("Sem drift: solta, a alavanca marca no máximo {}.", percent(tilt))
            }
            Drift::Measured { tilt, .. } if tilt < zone => {
                format!("Drift de {}, coberto pela zona morta de {}.", percent(tilt), percent(zone))
            }
            Drift::Measured { tilt, suggested } if tilt >= DEADZONE_MAX => format!(
                "Drift de {}. Nem a maior zona morta ({}) cobre: use o direcional ou outro controle.",
                percent(tilt),
                percent(suggested),
            ),
            Drift::Measured { tilt, suggested } => format!(
                "Drift de {}, acima da zona morta de {}. Com {} ele deixa de contar.",
                percent(tilt),
                percent(zone),
                percent(suggested),
            ),
        }
    }

    /// A zona morta a oferecer, quando a de agora não cobre o drift.
    pub fn offer(self, zone: f64) -> Option<f64> {
        match self {
            Drift::Measured { tilt, suggested } if tilt >= zone && tilt >= NOISE && suggested > zone => Some(suggested),
            _ => None,
        }
    }
}
