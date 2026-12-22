//! Sons de fliperama do Treino. Os três são calculados uma vez e tocam pelo mesmo `AudioContext`:
//! abrir um por som vazaria memória no WebView2.
use std::cell::RefCell;

use sf6_core::tones::{Tone, samples};
use wasm_bindgen::JsValue;
use web_sys::{AudioBuffer, AudioContext, AudioContextState};

struct Deck {
    ctx: AudioContext,
    sounds: Vec<(Tone, AudioBuffer)>,
}

impl Deck {
    fn open() -> Result<Deck, JsValue> {
        let ctx = AudioContext::new()?;
        let rate = ctx.sample_rate();
        let mut sounds = Vec::new();
        for tone in Tone::ALL {
            let wave = samples(tone, rate as u32);
            let buffer = ctx.create_buffer(1, wave.len() as u32, rate)?;
            buffer.copy_to_channel(&wave, 0)?;
            sounds.push((tone, buffer));
        }
        Ok(Deck { ctx, sounds })
    }

    fn play(&self, tone: Tone) -> Result<(), JsValue> {
        // o navegador abre o som suspenso até a pessoa tocar em alguma coisa
        if self.ctx.state() == AudioContextState::Suspended {
            let _ = self.ctx.resume()?;
        }
        if let Some((_, buffer)) = self.sounds.iter().find(|(t, _)| *t == tone) {
            let source = self.ctx.create_buffer_source()?;
            source.set_buffer(Some(buffer));
            source.connect_with_audio_node(&self.ctx.destination())?;
            source.start()?;
        }
        Ok(())
    }
}

/// Toca um dos sons. Sem placa de som, o treino segue mudo.
pub fn play(tone: Tone) {
    thread_local! {
        static DECK: RefCell<Option<Deck>> = const { RefCell::new(None) };
    }
    DECK.with_borrow_mut(|deck| {
        if deck.is_none() {
            *deck = Deck::open().ok();
        }
        if let Some(deck) = deck {
            let _ = deck.play(tone);
        }
    });
}
