//! Controles lidos pela casca, que funcionam com o jogo em foco. Mandam à interface o retrato de
//! todos os controles, no mapeamento padrão da API de gamepad do navegador.
//!
//! - Windows: XInput direto (`XInputGetState`) e, para DualShock 4, DualSense e DirectInput, os relatórios HID
//!   ([`crate::hid`]); os dois na mesma thread e só durante o Treino.
//! - Linux/macOS: gilrs, uma instância só, numa thread que dorme fora do Treino.
//!
//! Uma thread só para o app todo: ligar e desligar (cada visita ao Treino) só acorda e põe para dormir.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread::Thread;

use serde::Serialize;
use sf6_core::input::deadzone::{DEADZONE_DEFAULT, DEADZONE_MAX, apply_deadzone};

const BUTTONS: usize = 17;

/// O nome que o Chromium (WebView2) dá a um controle XInput: com o mesmo nome, a interface mostra
/// um controle só quando o navegador e a casca veem o mesmo aparelho.
pub const XINPUT_NAME: &str = "Xbox 360 Controller (XInput STANDARD GAMEPAD)";

/// Gatilho conta como apertado acima disso (o mesmo limite do XInput e do Chromium).
pub const TRIGGER_THRESHOLD: u8 = 30;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Pad {
    pub name: String,
    pub buttons: Vec<bool>,
    pub axes: Vec<f64>,
}

/// Um controle XInput no mapeamento padrão. `sticks` = [LX, LY, RX, RY] como o XInput entrega
/// (Y positivo para cima); no padrão do navegador, Y positivo é para baixo. Sem zona morta.
pub fn xinput_pad(buttons: u16, left_trigger: u8, right_trigger: u8, sticks: [i16; 4]) -> Pad {
    const BITS: [(u16, usize); 14] = [
        (0x1000, 0),  // A
        (0x2000, 1),  // B
        (0x4000, 2),  // X
        (0x8000, 3),  // Y
        (0x0100, 4),  // LB
        (0x0200, 5),  // RB
        (0x0020, 8),  // Back
        (0x0010, 9),  // Start
        (0x0040, 10), // L3
        (0x0080, 11), // R3
        (0x0001, 12), // cima
        (0x0002, 13), // baixo
        (0x0004, 14), // esquerda
        (0x0008, 15), // direita
    ];
    let mut out = vec![false; BUTTONS];
    for (bit, i) in BITS {
        out[i] = buttons & bit != 0;
    }
    out[6] = left_trigger > TRIGGER_THRESHOLD;
    out[7] = right_trigger > TRIGGER_THRESHOLD;
    let norm = |v: i16| (f64::from(v) / 32767.0).clamp(-1.0, 1.0);
    let axes = vec![norm(sticks[0]), -norm(sticks[1]), norm(sticks[2]), -norm(sticks[3])];
    Pad { name: XINPUT_NAME.to_owned(), buttons: out, axes }
}

/// A zona morta em uso, trocada com a leitura andando.
#[derive(Clone)]
pub struct Zone(Arc<AtomicU64>);

impl Default for Zone {
    fn default() -> Self {
        Zone(Arc::new(AtomicU64::new(DEADZONE_DEFAULT.to_bits())))
    }
}

impl Zone {
    /// Zero vale (o teste de drift lê a alavanca crua); o que não é número fica de fora.
    pub fn set(&self, v: f64) {
        if v.is_finite() {
            self.0.store(v.clamp(0.0, DEADZONE_MAX).to_bits(), Ordering::Relaxed);
        }
    }

    pub fn get(&self) -> f64 {
        f64::from_bits(self.0.load(Ordering::Relaxed))
    }
}

/// Aplica a zona morta às alavancas de cada controle.
pub fn calm(mut pads: Vec<Pad>, zone: f64) -> Vec<Pad> {
    pads.iter_mut().for_each(|p| apply_deadzone(&mut p.axes, zone));
    pads
}

/// Liga e desliga a leitura; a thread é criada na primeira vez e reaproveitada.
#[derive(Default)]
pub struct Pads {
    active: Arc<AtomicBool>,
    zone: Zone,
    worker: Option<Thread>,
    started: usize,
}

impl Pads {
    /// Começa a mandar retratos para `sink` (o novo `sink` substitui o anterior só se a thread ainda não existe;
    /// no app ele é sempre o mesmo: emitir o evento `pads`).
    pub fn start(&mut self, sink: impl Fn(&[Pad]) + Send + 'static) {
        self.active.store(true, Ordering::SeqCst);
        match &self.worker {
            Some(t) => t.unpark(),
            None => {
                let (active, zone) = (self.active.clone(), self.zone.clone());
                let handle = std::thread::Builder::new()
                    .name("controles".into())
                    .spawn(move || backend::run(&active, &zone, &sink))
                    .expect("thread dos controles");
                self.worker = Some(handle.thread().clone());
                self.started += 1;
            }
        }
    }

    /// Para de ler; a thread dorme até o próximo `start`.
    pub fn stop(&mut self) {
        self.active.store(false, Ordering::SeqCst);
    }

    /// Vale já para o próximo retrato.
    pub fn set_deadzone(&self, v: f64) {
        self.zone.set(v);
    }

    /// Quantas threads de leitura já foram criadas (sempre 0 ou 1).
    pub fn threads_started(&self) -> usize {
        self.started
    }
}

/// Espera enquanto a leitura está desligada. Devolve quando ligar de novo.
fn wait_active(active: &AtomicBool) {
    while !active.load(Ordering::SeqCst) {
        std::thread::park();
    }
}

#[cfg(windows)]
mod backend {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    use windows_sys::Win32::UI::Input::XboxController::{XINPUT_STATE, XInputGetState};

    use super::{Pad, Zone, calm, wait_active, xinput_pad};
    use crate::hid::Devices;

    const POLL: Duration = Duration::from_millis(4);
    /// Perguntar por um controle desconectado é caro no XInput, e a lista de aparelhos HID também: só de segundo
    /// em segundo.
    const PROBE: Duration = Duration::from_secs(1);

    pub fn run(active: &AtomicBool, zone: &Zone, sink: &dyn Fn(&[Pad])) {
        loop {
            wait_active(active);
            let mut connected = [false; 4];
            // fechados ao sair do Treino, com o fim desta volta
            let mut devices = Devices::default();
            let mut next_probe = Instant::now();
            let mut last: Option<Vec<Pad>> = None;
            while active.load(Ordering::SeqCst) {
                let probe = Instant::now() >= next_probe;
                if probe {
                    next_probe = Instant::now() + PROBE;
                    devices.probe();
                }
                let mut pads = Vec::new();
                for (i, slot) in connected.iter_mut().enumerate() {
                    if !*slot && !probe {
                        continue;
                    }
                    // SAFETY: XINPUT_STATE é dado simples; o XInput preenche a estrutura passada
                    let mut st: XINPUT_STATE = unsafe { std::mem::zeroed() };
                    *slot = unsafe { XInputGetState(i as u32, &mut st) } == 0;
                    if *slot {
                        let g = st.Gamepad;
                        pads.push(xinput_pad(
                            g.wButtons,
                            g.bLeftTrigger,
                            g.bRightTrigger,
                            [g.sThumbLX, g.sThumbLY, g.sThumbRX, g.sThumbRY],
                        ));
                    }
                }
                pads.extend(devices.read());
                let pads = calm(pads, zone.get());
                if last.as_ref() != Some(&pads) {
                    sink(&pads);
                    last = Some(pads);
                }
                std::thread::sleep(POLL);
            }
        }
    }
}

#[cfg(not(windows))]
pub use gilrs_map::{axis_index, button_index};

#[cfg(not(windows))]
mod gilrs_map {
    use gilrs::{Axis, Button};

    /// Índice do botão no mapeamento padrão (o mesmo do `navigator.getGamepads()`).
    pub fn button_index(b: Button) -> Option<usize> {
        Some(match b {
            Button::South => 0,
            Button::East => 1,
            Button::West => 2,
            Button::North => 3,
            Button::LeftTrigger => 4,
            Button::RightTrigger => 5,
            Button::LeftTrigger2 => 6,
            Button::RightTrigger2 => 7,
            Button::Select => 8,
            Button::Start => 9,
            Button::LeftThumb => 10,
            Button::RightThumb => 11,
            Button::DPadUp => 12,
            Button::DPadDown => 13,
            Button::DPadLeft => 14,
            Button::DPadRight => 15,
            Button::Mode => 16,
            _ => return None,
        })
    }

    /// Índice do eixo no mapeamento padrão e o sinal: no padrão do navegador, Y positivo é para baixo.
    pub fn axis_index(a: Axis) -> Option<(usize, f64)> {
        Some(match a {
            Axis::LeftStickX => (0, 1.0),
            Axis::LeftStickY => (1, -1.0),
            Axis::RightStickX => (2, 1.0),
            Axis::RightStickY => (3, -1.0),
            _ => return None,
        })
    }
}

#[cfg(not(windows))]
mod backend {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use gilrs::{Axis, Button, Gilrs, GilrsBuilder};

    use super::{BUTTONS, Pad, Zone, axis_index, button_index, calm, wait_active};

    const BUTTON_LIST: [Button; BUTTONS] = [
        Button::South,
        Button::East,
        Button::West,
        Button::North,
        Button::LeftTrigger,
        Button::RightTrigger,
        Button::LeftTrigger2,
        Button::RightTrigger2,
        Button::Select,
        Button::Start,
        Button::LeftThumb,
        Button::RightThumb,
        Button::DPadUp,
        Button::DPadDown,
        Button::DPadLeft,
        Button::DPadRight,
        Button::Mode,
    ];
    const AXES: [Axis; 4] = [Axis::LeftStickX, Axis::LeftStickY, Axis::RightStickX, Axis::RightStickY];

    fn snapshot(g: &Gilrs) -> Vec<Pad> {
        g.gamepads()
            .map(|(_, gp)| {
                let mut buttons = vec![false; BUTTONS];
                for b in BUTTON_LIST {
                    if let Some(i) = button_index(b) {
                        buttons[i] = gp.is_pressed(b);
                    }
                }
                let mut axes = vec![0.0; 4];
                for a in AXES {
                    if let Some((i, sign)) = axis_index(a) {
                        axes[i] = f64::from(gp.value(a)) * sign;
                    }
                }
                Pad { name: gp.name().to_owned(), buttons, axes }
            })
            .collect()
    }

    pub fn run(active: &AtomicBool, zone: &Zone, sink: &dyn Fn(&[Pad])) {
        // gatilho conta com pouco curso, como no navegador (o padrão do gilrs pede 75%)
        let Ok(mut g) = GilrsBuilder::new().set_axis_to_btn(0.12, 0.1).build() else {
            // sem suporte a controle nesta máquina: a interface segue com a API do navegador
            return;
        };
        loop {
            wait_active(active);
            let mut last: Option<Vec<Pad>> = None;
            let mut last_zone = zone.get();
            while active.load(Ordering::SeqCst) {
                let got = g.next_event_blocking(Some(Duration::from_millis(250))).is_some();
                // junta o que chegou de uma vez antes de mandar
                while g.next_event().is_some() {}
                // com outra zona morta, a alavanca parada também muda de valor
                let zone = zone.get();
                if !got && last.is_some() && zone == last_zone {
                    continue;
                }
                last_zone = zone;
                let now = calm(snapshot(&g), zone);
                if last.as_ref() != Some(&now) {
                    sink(&now);
                    last = Some(now);
                }
            }
        }
    }
}
