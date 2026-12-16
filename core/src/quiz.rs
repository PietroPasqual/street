//! Quiz de nível: três perguntas, cada resposta vale 0, 1 ou 2 pontos.
use serde::{Deserialize, Serialize};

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
