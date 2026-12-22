//! Acerta o relógio da casca com o da página. Os dois só andam para a frente e no mesmo passo, mas cada um conta do seu
//! zero: basta saber a diferença entre eles.

/// Uma diferença que salta mais que isto não é demora de entrega: o computador dormiu, ou a casca recomeçou a contar.
pub const JUMP_MS: f64 = 500.0;

/// A diferença entre os dois relógios. Um aviso da casca nunca chega antes de sair, então o que chegou mais rápido é o
/// que mais se aproxima da diferença verdadeira.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClockSync {
    offset: Option<f64>,
}

impl ClockSync {
    /// Quando `at` (relógio da casca) aconteceu no relógio da página; `arrival` é a hora em que o aviso chegou.
    /// Nunca devolve uma hora depois da chegada: um golpe "do futuro" atrasaria o julgamento dele.
    pub fn convert(&mut self, at: f64, arrival: f64) -> f64 {
        if !at.is_finite() {
            return arrival;
        }
        let gap = arrival - at;
        let offset = match self.offset {
            Some(known) if gap >= known && gap - known <= JUMP_MS => known,
            _ => gap,
        };
        self.offset = Some(offset);
        at + offset
    }
}
