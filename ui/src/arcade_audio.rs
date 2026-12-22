//! Sons de fliperama do Treino. Os três são calculados uma vez e tocam pelo mesmo `AudioContext`:
//! abrir um por som vazaria memória no WebView2.
use std::cell::RefCell;

use sf6_core::tones::{Tone, samples};
use wasm_bindgen::JsValue;
use web_sys::{AudioBuffer, AudioBufferSourceNode, AudioContext, AudioContextState};

struct Deck {
    ctx: AudioContext,
    sounds: Vec<(Tone, AudioBuffer)>,
    /// Os cliques marcados do ritmo, para poder calá-los.
    queued: Vec<AudioBufferSourceNode>,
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
        Ok(Deck { ctx, sounds, queued: Vec::new() })
    }

    /// Toca daqui a `delay` segundos, no relógio da placa de som: marcar pelo da página faria o ritmo tremer.
    fn play(&self, tone: Tone, delay: f64) -> Result<Option<AudioBufferSourceNode>, JsValue> {
        // o navegador abre o som suspenso até a pessoa tocar em alguma coisa
        if self.ctx.state() == AudioContextState::Suspended {
            let _ = self.ctx.resume()?;
        }
        let Some((_, buffer)) = self.sounds.iter().find(|(t, _)| *t == tone) else { return Ok(None) };
        let source = self.ctx.create_buffer_source()?;
        source.set_buffer(Some(buffer));
        source.connect_with_audio_node(&self.ctx.destination())?;
        source.start_with_when(self.ctx.current_time() + delay)?;
        Ok(Some(source))
    }

    #[allow(deprecated, reason = "o web-sys só marca o nome antigo; o método do navegador é o atual")]
    fn hush(&mut self) {
        for source in self.queued.drain(..) {
            let _ = source.stop();
        }
    }
}

thread_local! {
    static DECK: RefCell<Option<Deck>> = const { RefCell::new(None) };
}

/// Sem placa de som, o treino segue mudo.
fn with_deck(act: impl FnOnce(&mut Deck)) {
    DECK.with_borrow_mut(|deck| {
        if deck.is_none() {
            *deck = Deck::open().ok();
        }
        if let Some(deck) = deck {
            act(deck);
        }
    });
}

/// Toca um dos sons.
pub fn play(tone: Tone) {
    with_deck(|deck| {
        let _ = deck.play(tone, 0.0);
    });
}

/// Toca um clique em cada tempo, em segundos a partir de agora. Cala o ritmo que estava tocando.
pub fn play_rhythm(at: &[f64]) {
    with_deck(|deck| {
        deck.hush();
        deck.queued = at.iter().filter_map(|&s| deck.play(Tone::Step, s).ok().flatten()).collect();
    });
}

/// Cala o ritmo, se houver um tocando.
pub fn hush() {
    DECK.with_borrow_mut(|deck| {
        if let Some(deck) = deck {
            deck.hush();
        }
    });
}
