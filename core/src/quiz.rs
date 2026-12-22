//! Quiz de nível (três perguntas, cada resposta vale 0, 1 ou 2 pontos) e quiz de frame data (Plus, Safe ou Punível).
use serde::{Deserialize, Serialize};

use crate::data::{Character, characters};
use crate::moves::{FrameMove, quiz_moves};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Iniciante,
    Intermediario,
    Avancado,
}

impl Level {
    pub fn label(self) -> &'static str {
        match self {
            Level::Iniciante => "Iniciante",
            Level::Intermediario => "Intermediário",
            Level::Avancado => "Avançado",
        }
    }

    /// Dificuldade dos lutadores recomendados para este nível (1 a 3).
    pub fn difficulty(self) -> u8 {
        match self {
            Level::Iniciante => 1,
            Level::Intermediario => 2,
            Level::Avancado => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Question {
    pub text: &'static str,
    /// Da que vale 0 ponto à que vale 2.
    pub answers: [&'static str; 3],
}

pub const QUESTIONS: [Question; 3] = [
    Question {
        text: "Há quanto tempo você joga jogos de luta?", answers: ["Estou começando", "Alguns meses", "Anos"]
    },
    Question { text: "Você já faz combos de 3 golpes ou mais?", answers: ["Ainda não", "No treino", "Em partida"] },
    Question {
        text: "Você já cancela um golpe num especial?", answers: ["Não sei o que é", "Às vezes", "Sempre"]
    },
];

/// Soma os pontos (cada resposta conta no máximo 2): 0–1 Iniciante, 2–4 Intermediário, 5 ou mais Avançado.
pub fn level_from_answers(answers: &[u8]) -> Level {
    let total: u32 = answers.iter().map(|&a| u32::from(a.min(2))).sum();
    match total {
        0..=1 => Level::Iniciante,
        2..=4 => Level::Intermediario,
        _ => Level::Avancado,
    }
}

// ---------- quiz de frame data ----------

/// O que fazer depois de defender um golpe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnBlock {
    /// Quem bateu age primeiro.
    Plus,
    /// Você age primeiro, mas nada alcança a tempo.
    Safe,
    /// Dá tempo de acertar.
    Punishable,
}

/// Os golpes mais rápidos começam em 4 frames: até -3, nada pune (fora o Sun Veil OD da Ingrid, que já nasce ativo).
pub const PUNISH_AT: i32 = -4;

impl OnBlock {
    pub const ALL: [OnBlock; 3] = [OnBlock::Plus, OnBlock::Safe, OnBlock::Punishable];

    pub fn of(on_block: i32) -> OnBlock {
        match on_block {
            1.. => OnBlock::Plus,
            n if n > PUNISH_AT => OnBlock::Safe,
            _ => OnBlock::Punishable,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            OnBlock::Plus => "Plus",
            OnBlock::Safe => "Safe",
            OnBlock::Punishable => "Punível",
        }
    }

    pub fn meaning(self) -> &'static str {
        match self {
            OnBlock::Plus => "+1 ou mais: o rival age antes de você",
            OnBlock::Safe => "de 0 a -3: quase nada alcança a tempo",
            OnBlock::Punishable => "-4 ou menos: dá para punir",
        }
    }
}

/// Uma pergunta do quiz: que golpe, de quem.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameQuestion {
    pub fighter: &'static Character,
    pub mv: &'static FrameMove,
    pub answer: OnBlock,
}

/// Sorteio que se repete com a mesma semente (xorshift).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dice(u32);

impl Dice {
    pub fn new(seed: u32) -> Dice {
        Dice(seed.max(1))
    }

    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as usize % sides.max(1)
    }
}

/// Sorteia a próxima pergunta: primeiro a resposta, para as três saírem parecido, depois o golpe.
/// `rival` limita a um lutador; `last` não se repete.
pub fn frame_question(dice: &mut Dice, rival: Option<&str>, last: Option<FrameQuestion>) -> Option<FrameQuestion> {
    let fighters: Vec<&'static Character> = characters().iter().filter(|c| rival.is_none_or(|r| r == c.id)).collect();
    // um lutador pode não ter nenhum golpe de uma das respostas: aí sorteia de novo
    for _ in 0..40 {
        let fighter = *fighters.get(dice.roll(fighters.len()))?;
        let answer = OnBlock::ALL[dice.roll(3)];
        let moves: Vec<&FrameMove> = quiz_moves(&fighter.id)
            .into_iter()
            .filter(|m| m.on_block().map(OnBlock::of) == Some(answer))
            .filter(|m| last.is_none_or(|q| q.fighter.id != fighter.id || q.mv != *m))
            .collect();
        if let Some(mv) = moves.get(dice.roll(moves.len())) {
            return Some(FrameQuestion { fighter, mv, answer });
        }
    }
    None
}
