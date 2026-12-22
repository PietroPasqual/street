//! O ritmo do combo: um clique por golpe, com o passo dele aceso.
use std::time::Duration;

use leptos::prelude::*;
use sf6_core::history::Tempo;
use sf6_core::input::combo::Step;
use sf6_core::input::log::FRAME_MS;
use sf6_core::piece::Piece;
use sf6_core::rhythm::{Beat, rhythm};

use crate::arcade_audio;

/// Respiro entre pedir o ritmo e o primeiro clique.
const LEAD_MS: f64 = 300.0;
/// Quanto cada passo fica aceso com o clique dele.
const LIT_MS: f64 = 160.0;

/// Os tempos do combo inteiro, dos quais o trecho leva a parte dele.
pub fn beats_of(fighter: &str, steps: &[Step], tempo: Option<&Tempo>, piece: Option<Piece>) -> Vec<Beat> {
    let (start, end) = piece.unwrap_or((0, usize::MAX));
    let all = rhythm(fighter, steps, tempo).unwrap_or_default();
    let mut own: Vec<_> = all.into_iter().filter(|b| (start..=end).contains(&b.step)).collect();
    own.iter_mut().for_each(|b| b.step -= start);
    if let Some(first) = own.first_mut() {
        first.frames = 0;
    }
    own
}

#[derive(Clone, Copy)]
pub struct Metronome {
    /// "Mais devagar": metade da velocidade.
    pub slow: RwSignal<bool>,
    /// O passo que soa agora.
    pub lit: RwSignal<Option<usize>>,
    seq: StoredValue<u32>,
}

impl Metronome {
    /// Um por tela: ao sair dela, o som para.
    pub fn new() -> Self {
        on_cleanup(arcade_audio::hush);
        Metronome { slow: RwSignal::new(false), lit: RwSignal::new(None), seq: StoredValue::new(0) }
    }

    pub fn stop(self) {
        self.seq.update_value(|n| *n += 1);
        self.lit.set(None);
        arcade_audio::hush();
    }

    /// Toca do começo. Devolve `false` quando não há o que tocar.
    pub fn play(self, beats: &[Beat]) -> bool {
        if beats.is_empty() {
            return false;
        }
        self.stop();
        let Self { lit, seq, slow } = self;
        let id = seq.get_value();
        let speed = if slow.get_untracked() { 2.0 } else { 1.0 };
        let mut at = LEAD_MS;
        let mut clicks = Vec::new();
        for beat in beats {
            at += f64::from(beat.frames) * FRAME_MS * speed;
            clicks.push(at / 1000.0);
            let light = move |on: Option<usize>, from: Option<usize>, after: f64| {
                set_timeout(
                    move || {
                        let playing = seq.try_get_value() == Some(id);
                        if playing && from.is_none_or(|step| lit.get_untracked() == Some(step)) {
                            lit.set(on);
                        }
                    },
                    Duration::from_millis(after as u64),
                );
            };
            light(Some(beat.step), None, at);
            light(None, Some(beat.step), at + LIT_MS);
        }
        arcade_audio::play_rhythm(&clicks);
        true
    }
}
