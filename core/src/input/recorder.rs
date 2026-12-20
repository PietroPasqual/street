use std::collections::HashSet;

use super::direction::{SocdMode, numpad_with_socd};
use super::types::{Button, Dir, Entry, InputEvent};

pub const SIMULTANEOUS_MS: f64 = 30.0;
const MAX_ENTRIES: usize = 300;

/// Transforma eventos de tecla/botão em um histórico de direções e apertos.
#[derive(Clone, Debug)]
pub struct Recorder {
    held: HashSet<Dir>,
    list: Vec<Entry>,
    last_dir: u8,
    facing_right: bool,
    socd: SocdMode,
}

impl Recorder {
    pub fn new(facing_right: bool) -> Self {
        Recorder { held: HashSet::new(), list: Vec::new(), last_dir: 5, facing_right, socd: SocdMode::UpPriority }
    }

    pub fn set_socd(&mut self, socd: SocdMode) {
        self.socd = socd;
        self.last_dir = numpad_with_socd(&self.held, self.facing_right, self.socd);
    }

    pub fn set_facing(&mut self, facing_right: bool) {
        self.facing_right = facing_right;
        self.last_dir = numpad_with_socd(&self.held, self.facing_right, self.socd);
    }

    pub fn feed(&mut self, e: &InputEvent) {
        if e.control.dir().is_some() {
            if self.track(e) {
                self.push(Entry { t: e.t, dir: self.last_dir, press: vec![] });
            }
            return;
        }
        if let (Some(button), true) = (e.control.button(), e.down) {
            self.press(button, e.t);
        }
    }

    /// Só acompanha quais direções estão seguradas, sem gravar no histórico (leitura pausada).
    /// Devolve true se a direção numpad mudou.
    pub fn track(&mut self, e: &InputEvent) -> bool {
        let Some(dir) = e.control.dir() else { return false };
        if e.down {
            self.held.insert(dir);
        } else {
            self.held.remove(&dir);
        }
        let now = numpad_with_socd(&self.held, self.facing_right, self.socd);
        let changed = now != self.last_dir;
        self.last_dir = now;
        changed
    }

    pub fn entries(&self) -> &[Entry] {
        &self.list
    }

    pub fn reset(&mut self) {
        self.list.clear();
    }

    fn press(&mut self, button: Button, t: f64) {
        // junta com o último aperto, mesmo que a direção tenha mudado no meio (PP feito durante o movimento)
        if let Some(last) = self.list.iter_mut().rev().find(|x| !x.press.is_empty())
            && t - last.t <= SIMULTANEOUS_MS
            && !last.press.contains(&button)
        {
            last.press.push(button);
            return;
        }
        let dir = self.last_dir;
        self.push(Entry { t, dir, press: vec![button] });
    }

    fn push(&mut self, entry: Entry) {
        self.list.push(entry);
        if self.list.len() > MAX_ENTRIES {
            self.list.remove(0);
        }
    }
}
