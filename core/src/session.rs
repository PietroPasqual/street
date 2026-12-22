//! Estatística de uma sessão de treino num combo: de que lado da tela ele sai e em que passo ele quebra.
use crate::input::combo::Step;
use crate::input::judge::Attempt;

/// Tentativas de um lado num passo antes de o app apontar o dedo: com uma ou duas, qualquer escorregão vira 0%.
pub const MIN_SAMPLE: u32 = 3;

/// De que lado da tela a pessoa está. Do lado esquerdo o lutador olha para a direita.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    P1,
    P2,
}

impl Side {
    pub const BOTH: [Side; 2] = [Side::P1, Side::P2];

    pub fn facing(right: bool) -> Side {
        if right { Side::P1 } else { Side::P2 }
    }

    pub fn label(self) -> &'static str {
        match self {
            Side::P1 => "P1",
            Side::P2 => "P2",
        }
    }
}

/// Acertos em tentativas.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub attempts: u32,
    pub hits: u32,
}

impl Tally {
    fn count(&mut self, hit: bool) {
        self.attempts += 1;
        self.hits += u32::from(hit);
    }

    /// Taxa de acerto em %, arredondada para baixo: 100% só sem nenhum erro. `None` sem tentativas.
    pub fn rate(self) -> Option<u32> {
        (self.hits * 100).checked_div(self.attempts)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SideStats {
    pub tally: Tally,
    /// Maior sequência de acertos deste lado.
    pub best: u32,
    streak: u32,
}

/// O passo que mais quebra, e de que lado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bottleneck {
    pub step: usize,
    pub side: Side,
    pub rate: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Session {
    sides: [SideStats; 2],
    /// Um por passo do combo; `None` nos que o leitor não confere.
    steps: Vec<Option<[Tally; 2]>>,
}

impl Session {
    pub fn new(steps: &[Step]) -> Self {
        Session {
            sides: Default::default(),
            steps: steps.iter().map(|s| s.verifiable.then(Default::default)).collect(),
        }
    }

    /// Conta uma tentativa: os passos antes da quebra saíram, o da quebra não, e os de depois nem foram tentados.
    pub fn record(&mut self, side: Side, attempt: &Attempt) {
        let stats = &mut self.sides[side as usize];
        stats.tally.count(attempt.success);
        stats.streak = if attempt.success { stats.streak + 1 } else { 0 };
        stats.best = stats.best.max(stats.streak);
        let reached = attempt.failed_step.map_or(self.steps.len(), |i| i + 1);
        for (i, step) in self.steps.iter_mut().enumerate().take(reached) {
            if let Some(tallies) = step {
                tallies[side as usize].count(attempt.failed_step != Some(i));
            }
        }
    }

    pub fn side(&self, side: Side) -> SideStats {
        self.sides[side as usize]
    }

    /// Acertos de um passo num lado; vazio nos passos que o leitor não confere.
    pub fn step(&self, i: usize, side: Side) -> Tally {
        self.steps.get(i).copied().flatten().map_or_else(Tally::default, |t| t[side as usize])
    }

    /// Os dois lados somados.
    pub fn total(&self) -> Tally {
        let [p1, p2] = self.sides.map(|s| s.tally);
        Tally { attempts: p1.attempts + p2.attempts, hits: p1.hits + p2.hits }
    }

    /// Tentativas que faltam para algum lado ter amostra que chegue.
    pub fn missing(&self) -> u32 {
        MIN_SAMPLE.saturating_sub(self.sides.iter().map(|s| s.tally.attempts).max().unwrap_or(0))
    }

    /// O passo com a menor taxa de acerto; empate fica com o que vem antes no combo. `None` se nada quebrou.
    pub fn bottleneck(&self) -> Option<Bottleneck> {
        let all = (0..self.steps.len()).flat_map(|step| Side::BOTH.map(|side| (step, side)));
        all.filter_map(|(step, side)| {
            let tally = self.step(step, side);
            let rate = tally.rate().filter(|&r| tally.attempts >= MIN_SAMPLE && r < 100)?;
            Some(Bottleneck { step, side, rate })
        })
        .min_by_key(|b| (b.rate, b.step, b.side))
    }
}
