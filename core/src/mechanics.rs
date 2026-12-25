//! Mecânicas que dão nome aos combos (Drive Rush, Tornado, Roman Cancel...), para achar todos os que usam uma delas.
use crate::data::{Combo, Resource, Situation};

#[derive(Debug, PartialEq, Eq)]
pub struct Mechanic {
    pub id: &'static str,
    pub label: &'static str,
    /// Outros nomes pelos quais a mecânica é procurada.
    pub aliases: &'static str,
    /// Como ela aparece escrita no combo.
    words: &'static [&'static str],
    situation: Option<Situation>,
    resource: Option<Resource>,
    position: Option<&'static str>,
}

const fn written(
    id: &'static str,
    label: &'static str,
    aliases: &'static str,
    words: &'static [&'static str],
) -> Mechanic {
    Mechanic { id, label, aliases, words, situation: None, resource: None, position: None }
}

const COUNTER_HIT: Mechanic = Mechanic {
    situation: Some(Situation::Counter),
    ..written("counter-hit", "Counter Hit", "CH contragolpe", &["CH"])
};
const CORNER: Mechanic = Mechanic {
    situation: Some(Situation::Canto),
    position: Some("canto"),
    ..written("canto", "Canto", "corner parede", &[])
};

const SF6: &[Mechanic] = &[
    written("drive-rush", "Drive Rush", "DR DRC", &["DR", "DRC"]),
    written("drive-impact", "Drive Impact", "DI", &["DI"]),
    written("punish-counter", "Punish Counter", "PC punição", &["PC"]),
    COUNTER_HIT,
    CORNER,
    Mechanic {
        resource: Some(Resource::Super),
        ..written("super-art", "Super Art", "SA1 SA2 SA3 CA", &["SA1", "SA2", "SA3", "CA"])
    },
];
const TEKKEN8: &[Mechanic] = &[
    written("tornado", "Tornado", "T!", &["T!"]),
    Mechanic {
        situation: Some(Situation::Parede),
        ..written("parede", "Parede", "wall break splat W! WB!", &["W!", "WB!"])
    },
    Mechanic { resource: Some(Resource::Heat), ..written("heat", "Heat", "H! HB! burst smash dash", &["H!", "HB!"]) },
    COUNTER_HIT,
];
const GGST: &[Mechanic] = &[
    written("roman-cancel", "Roman Cancel", "RC RRC PRC", &["RRC", "PRC", "BRC", "YRC", "RC"]),
    written("quebra-de-parede", "Quebra de parede", "wall break splat WS", &["WS"]),
    COUNTER_HIT,
    written("clean-hit", "Clean Hit", "CL", &["CL"]),
    CORNER,
];

const GBVSR: &[Mechanic] = &[
    written("raging-strike", "Raging Strike", "RS RC raging chain bravura", &["RS"]),
    Mechanic {
        resource: Some(Resource::Skybound),
        ..written(
            "skybound",
            "Barra Skybound",
            "SBA SSBA ultimate skill skybound art",
            &["236236H", "236236U", "214214H", "236U", "214U", "623U", "22U", "[2]8U", "[4]6U"],
        )
    },
    COUNTER_HIT,
    CORNER,
];

const XKO: &[Mechanic] = &[
    written("super-1", "Super 1", "S1 barra", &["Super1"]),
    written("super-2", "Super 2", "S2 barra", &["Super2"]),
    written("ultimate", "Ultimate", "S1+S2 três barras", &["Ultimate"]),
    // o colchete vem logo antes do botão: `2[S1]`, `j.[H]`
    written("golpe-segurado", "Golpe segurado", "carregado critical strike", &["[M]", "[H]", "[S1]", "[S2]"]),
    written("super-pulo", "Super pulo", "sj super jump", &["9sj", "8sj", "7sj", "sj"]),
    written("agarrao", "Agarrão", "throw M+H", &["Throw", "4Throw"]),
    CORNER,
];

const BBCF: &[Mechanic] = &[
    written("rapid-cancel", "Rapid Cancel", "RC A+B+C heat", &["RC"]),
    written("crush-trigger", "Crush Trigger", "CT A+B quebra de guarda guard crush", &["CT"]),
    written("overdrive", "Overdrive", "OD EA A+B+C+D burst exceed accel", &["OD", "EA"]),
    written("pulo-alto", "Pulo alto", "hjc high jump super", &["hjc"]),
    written("agarrao", "Agarrão", "throw B+C", &["Throw", "4Throw"]),
    Mechanic { words: &["CH", "FC"], aliases: "CH FC contragolpe fatal counter", ..COUNTER_HIT },
    CORNER,
];

/// As mecânicas de um jogo, na ordem do filtro.
pub fn mechanics_for(game_id: &str) -> &'static [Mechanic] {
    match game_id {
        "tekken8" => TEKKEN8,
        "ggst" => GGST,
        "gbvsr" => GBVSR,
        "2xko" => XKO,
        "bbcf" => BBCF,
        _ => SF6,
    }
}

/// A palavra inteira no comando: `DR` não casa com `DRC`, e `T!` pode vir colado no fim de um golpe.
fn has_word(input: &str, word: &str) -> bool {
    let joins = |c: char| c.is_ascii_alphanumeric();
    input.match_indices(word).any(|(at, _)| {
        let before = input[..at].chars().next_back();
        let after = input[at + word.len()..].chars().next();
        !before.is_some_and(joins) && !after.is_some_and(|c| joins(c) || c == '!')
    })
}

impl Mechanic {
    pub fn matches(&self, combo: &Combo) -> bool {
        self.words.iter().any(|w| has_word(&combo.input, w))
            || self.situation.is_some_and(|s| combo.situation == Some(s))
            || self.resource.is_some_and(|r| combo.resource == r)
            || self.position.is_some_and(|p| combo.position.as_deref() == Some(p))
    }
}
