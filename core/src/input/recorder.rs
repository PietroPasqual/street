use std::collections::HashSet;

use super::direction::{SocdMode, numpad_with_socd};
use super::layout::Layout;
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
    layout: Layout,
    /// Desde quando a direção de agora vale.
    dir_since: f64,
    /// Primeira mudança de direção ainda fora do histórico (feita na pausa).
    unrecorded: Option<f64>,
}

impl Recorder {
    pub fn new(facing_right: bool) -> Self {
        Recorder {
            held: HashSet::new(),
            list: Vec::new(),
            last_dir: 5,
            facing_right,
            socd: SocdMode::default(),
            layout: Layout::default(),
            dir_since: 0.0,
            unrecorded: None,
        }
    }

    /// O jogo diz quais botões cada controle aperta.
    pub fn set_layout(&mut self, layout: Layout) {
        self.layout = layout;
    }

    pub fn set_socd(&mut self, socd: SocdMode) {
        self.socd = socd;
        self.last_dir = numpad_with_socd(&self.held, self.facing_right, self.socd);
    }

    /// Trocou de lado em `t`: quem segura trás passa a segurar frente.
    pub fn set_facing(&mut self, facing_right: bool, t: f64) {
        self.facing_right = facing_right;
        let now = numpad_with_socd(&self.held, self.facing_right, self.socd);
        if now != self.last_dir {
            self.last_dir = now;
            self.dir_since = t;
        }
    }

    pub fn feed(&mut self, e: &InputEvent) {
        if e.control.dir().is_some() {
            if self.track(e) {
                self.unrecorded = None;
                self.push(Entry { t: e.t, dir: self.last_dir, press: vec![], ..Entry::default() });
            }
            return;
        }
        for &button in self.layout.presses(e.control) {
            if e.down { self.press(button, e.t) } else { self.release(button, e.t) }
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
        if changed {
            self.dir_since = e.t;
            self.unrecorded.get_or_insert(e.t);
        }
        changed
    }

    /// Acerta o histórico com a direção segurada agora, se ela mudou sem ser gravada (na pausa ou ao zerar),
    /// com a hora em que mudou de verdade: sem isso, uma carga já solta continuaria valendo.
    pub fn sync(&mut self) {
        if let Some(t) = self.unrecorded.take()
            && !self.list.is_empty()
            && t < self.dir_since
        {
            self.push(Entry { t, dir: 5, press: vec![], ..Entry::default() });
        }
        if self.list.last().map_or(5, |e| e.dir) != self.last_dir {
            self.push(Entry { t: self.dir_since, dir: self.last_dir, press: vec![], ..Entry::default() });
        }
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
        self.push(Entry { t, dir, press: vec![button], ..Entry::default() });
    }

    /// Guarda no próprio aperto quando o botão subiu.
    fn release(&mut self, button: Button, t: f64) {
        if let Some(own) = self.list.iter_mut().rev().find(|x| x.press.contains(&button))
            && own.up.iter().all(|(b, _)| *b != button)
        {
            own.up.push((button, t));
        }
    }

    /// Os eventos vêm de fontes diferentes (casca, navegador), e o juiz conta com a ordem: o tempo nunca volta.
    fn push(&mut self, entry: Entry) {
        let t = self.list.last().map_or(entry.t, |last| entry.t.max(last.t));
        self.list.push(Entry { t, ..entry });
        if self.list.len() > MAX_ENTRIES {
            self.list.remove(0);
        }
    }
}
