//! Controles lidos pela casca (gilrs; XInput no Windows), que funcionam com o jogo em foco.
//! Mandam à interface o retrato de todos os controles, no mapeamento padrão da API de gamepad.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use gilrs::{Axis, Button, Gilrs};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Runtime};

const BUTTONS: usize = 17;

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

const ALL_BUTTONS: [Button; BUTTONS] = [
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
const ALL_AXES: [Axis; 4] = [Axis::LeftStickX, Axis::LeftStickY, Axis::RightStickX, Axis::RightStickY];

#[derive(Serialize, Clone, PartialEq)]
pub struct Pad {
    pub name: String,
    pub buttons: Vec<bool>,
    pub axes: Vec<f64>,
}

#[derive(Serialize, Clone)]
struct PadsEvent<'a> {
    at: f64,
    pads: &'a [Pad],
}

fn snapshot(g: &Gilrs) -> Vec<Pad> {
    g.gamepads()
        .map(|(_, gp)| {
            let mut buttons = vec![false; BUTTONS];
            for b in ALL_BUTTONS {
                if let Some(i) = button_index(b) {
                    buttons[i] = gp.is_pressed(b);
                }
            }
            let mut axes = vec![0.0; 4];
            for a in ALL_AXES {
                if let Some((i, sign)) = axis_index(a) {
                    axes[i] = f64::from(gp.value(a)) * sign;
                }
            }
            Pad { name: gp.name().to_owned(), buttons, axes }
        })
        .collect()
}

/// Leitura em andamento; parar leva no máximo um quarto de segundo.
#[derive(Default)]
pub struct Pads {
    stop: Option<Arc<AtomicBool>>,
}

impl Pads {
    pub fn start<R: Runtime>(&mut self, app: AppHandle<R>) {
        if self.stop.is_some() {
            return;
        }
        let stop = Arc::new(AtomicBool::new(false));
        self.stop = Some(stop.clone());
        std::thread::spawn(move || {
            // sem suporte a controle nesta máquina: a interface segue com a API do navegador
            let Ok(mut g) = Gilrs::new() else { return };
            let mut last: Option<Vec<Pad>> = None;
            while !stop.load(Ordering::Relaxed) {
                let got = g.next_event_blocking(Some(Duration::from_millis(250))).is_some();
                // junta o que chegou de uma vez antes de mandar
                while g.next_event().is_some() {}
                if !got && last.is_some() {
                    continue;
                }
                let now = snapshot(&g);
                if last.as_ref() != Some(&now) {
                    let _ = app.emit("pads", PadsEvent { at: crate::keyboard::epoch_ms(), pads: &now });
                    last = Some(now);
                }
            }
        });
    }

    pub fn stop(&mut self) {
        if let Some(s) = self.stop.take() {
            s.store(true, Ordering::Relaxed);
        }
    }
}
