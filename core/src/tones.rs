//! Os três sons do Treino, calculados amostra por amostra: nada de arquivo de áudio para carregar.
use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Passo certo: o clique seco de um botão de fliperama.
    Step,
    /// Combo fechado: um acorde curto.
    Combo,
    /// Erro ou contagem zerada: um pulso grave e suave.
    Miss,
}

impl Tone {
    pub const ALL: [Tone; 3] = [Tone::Step, Tone::Combo, Tone::Miss];

    fn seconds(self) -> f64 {
        match self {
            Tone::Step => 0.03,
            Tone::Combo => 0.42,
            Tone::Miss => 0.24,
        }
    }

    /// Altura do pico, de 0 a 1.
    fn peak(self) -> f64 {
        match self {
            Tone::Step => 0.2,
            Tone::Combo => 0.24,
            Tone::Miss => 0.3,
        }
    }
}

/// Dó maior: cada nota entra um pouco depois da outra, como num dedilhado.
const CHORD: [f64; 3] = [523.25, 659.26, 783.99];
const STRUM: f64 = 0.018;
/// Entrada e saída suaves, para o alto-falante não estalar.
const RAMP: f64 = 0.0012;

fn decay(t: f64, tau: f64) -> f64 {
    (-t / tau).exp()
}

fn sine(hz: f64, t: f64) -> f64 {
    (TAU * hz * t).sin()
}

/// Chiado sempre igual, para o clique soar idêntico a cada aperto.
fn hiss(seed: &mut u32) -> f64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    f64::from(*seed) / f64::from(u32::MAX) * 2.0 - 1.0
}

/// As amostras de um som na taxa da placa de áudio, em mono, de -1 a 1.
pub fn samples(tone: Tone, rate: u32) -> Vec<f32> {
    let rate = f64::from(rate);
    let length = (tone.seconds() * rate).round() as usize;
    let mut seed = 0x9e37_79b9;
    let mut phase = 0.0;
    let raw: Vec<f64> = (0..length)
        .map(|n| {
            let t = n as f64 / rate;
            let wave = match tone {
                Tone::Step => {
                    hiss(&mut seed) * decay(t, 0.0018) * 0.5
                        + sine(1850.0, t) * decay(t, 0.004) * 0.6
                        + sine(240.0, t) * decay(t, 0.008) * 0.5
                }
                Tone::Combo => CHORD
                    .iter()
                    .zip(0u8..)
                    .map(|(&hz, i)| {
                        let t = t - f64::from(i) * STRUM;
                        if t < 0.0 {
                            0.0
                        } else {
                            (sine(hz, t) + sine(hz * 2.0, t) * 0.22) * (t / 0.004).min(1.0) * decay(t, 0.1)
                        }
                    })
                    .sum(),
                Tone::Miss => {
                    let hz = 88.0 + 44.0 * decay(t, 0.06);
                    phase += TAU * hz / rate;
                    (phase.sin() + (phase * 2.0).sin() * 0.2) * (t / 0.012).min(1.0) * decay(t, 0.07)
                }
            };
            let edge = (t / RAMP).min((length - 1 - n) as f64 / rate / (RAMP * 6.0)).min(1.0);
            wave * edge
        })
        .collect();
    let loudest = raw.iter().fold(0.0f64, |m, s| m.max(s.abs()));
    raw.iter().map(|s| (s / loudest * tone.peak()) as f32).collect()
}
