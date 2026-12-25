//! Jogos de luta que o app conhece. Só os disponíveis podem ser escolhidos; os outros aparecem como "em breve".
use crate::data::{Resource, Situation};
use crate::notation::{self, Notation};

/// Chave do localStorage com o id do jogo escolhido.
pub const GAME_KEY: &str = "hitconfirm:jogo";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Game {
    pub id: &'static str,
    pub name: &'static str,
    /// Nome curto, para etiquetas.
    pub short: &'static str,
    pub available: bool,
    /// Lutador do retrato no cartão do jogo.
    pub cover: &'static str,
    /// Chave do progresso deste jogo no localStorage.
    pub progress_key: &'static str,
    /// Fonte do conteúdo, no rodapé do menu.
    pub reference: &'static str,
    /// Título dos golpes de barra cheia na página do lutador.
    pub supers_title: &'static str,
    /// Título da seção de golpes especiais na página do lutador.
    pub specials_title: &'static str,
    /// Complemento da legenda da tabela de especiais.
    pub specials_suffix: &'static str,
    /// Legenda da tabela de supers na página do lutador.
    pub supers_note: &'static str,
    /// Recursos que os combos deste jogo gastam, na ordem do filtro.
    pub resources: &'static [Resource],
    /// Situações do filtro de combos deste jogo.
    pub situations: &'static [Situation],
    pub notation: &'static Notation,
    /// O jogo tem esquema de controle simplificado (Moderno no SF6, NEXUS no Strive).
    pub has_modern: bool,
    /// Rótulo do controle simplificado (ex.: "Moderno", "NEXUS").
    pub modern_label: &'static str,
    pub modern_notation: &'static Notation,
}

/// Situações dos jogos 2D (SF6, Strive, Granblue, 2XKO e BlazBlue).
const CLASSIC_SITUATIONS: &[Situation] = &[
    Situation::Confirmacao,
    Situation::Punicao,
    Situation::AntiAereo,
    Situation::Counter,
    Situation::Canto,
    Situation::Pulo,
];

pub const GAMES: [Game; 6] = [
    Game {
        id: "sf6",
        name: "Street Fighter 6",
        short: "SF6",
        available: true,
        cover: "ryu",
        progress_key: "sf6guia:progress",
        reference: "Street Fighter 6, Temporada 4 (17/12/2026)",
        supers_title: "Super Arts",
        specials_title: "Golpes especiais",
        specials_suffix: " no controle Clássico",
        supers_note: "Gastam a barra de Super",
        resources: &[Resource::Nenhum, Resource::Drive, Resource::Super],
        situations: CLASSIC_SITUATIONS,
        notation: &notation::SF6,
        has_modern: true,
        modern_label: "Moderno",
        modern_notation: &notation::SF6_MODERN,
    },
    Game {
        id: "tekken8",
        name: "Tekken 8",
        short: "Tekken 8",
        available: true,
        cover: "jin",
        progress_key: "hitconfirm:progress:tekken8",
        reference: "Tekken 8, combos da Wavu Wiki (versão conferida na página de cada lutador)",
        supers_title: "Rage Art e Heat Smash",
        specials_title: "Heat Engagers",
        specials_suffix: " que ativam o Heat",
        supers_note: "A Rage Art sai com pouca vida; o Heat Smash gasta o Heat",
        resources: &[Resource::Nenhum, Resource::Heat],
        situations: &[Situation::Confirmacao, Situation::Punicao, Situation::Counter, Situation::Parede],
        notation: &notation::TEKKEN,
        has_modern: false,
        modern_label: "",
        modern_notation: &notation::TEKKEN,
    },
    Game {
        id: "ggst",
        name: "Guilty Gear -Strive-",
        short: "GGST",
        available: true,
        cover: "sol",
        progress_key: "hitconfirm:progress:ggst",
        reference: "Guilty Gear -Strive-, Ver. 2.04 (Battle 5.04) — combos da wiki Dustloop",
        supers_title: "Overdrives",
        specials_title: "Golpes especiais",
        specials_suffix: " no controle Clássico",
        supers_note: "Gastam metade da Tensão",
        resources: &[Resource::Nenhum, Resource::Tension],
        situations: CLASSIC_SITUATIONS,
        notation: &notation::GGST,
        has_modern: true,
        modern_label: "NEXUS",
        modern_notation: &notation::GGST_NEXUS,
    },
    Game {
        id: "gbvsr",
        name: "Granblue Fantasy Versus: Rising",
        short: "GBVSR",
        available: true,
        cover: "gran",
        progress_key: "hitconfirm:progress:gbvsr",
        reference: "Granblue Fantasy Versus: Rising, combos da wiki Dustloop (versão conferida na página de cada lutador)",
        supers_title: "Skybound Arts",
        specials_title: "Golpes especiais",
        specials_suffix: " com o comando técnico",
        supers_note: "Pedem a barra Skybound cheia",
        resources: &[Resource::Nenhum, Resource::Skybound, Resource::Bravery],
        situations: CLASSIC_SITUATIONS,
        notation: &notation::GBVSR,
        has_modern: false,
        modern_label: "",
        modern_notation: &notation::GBVSR,
    },
    Game {
        id: "2xko",
        name: "2XKO",
        short: "2XKO",
        available: true,
        cover: "ekko",
        progress_key: "hitconfirm:progress:2xko",
        reference: "2XKO, combos da 2XKO Wiki (data de cada página na página do campeão)",
        supers_title: "Supers e Ultimate",
        specials_title: "Golpes especiais",
        specials_suffix: " com S1 e S2",
        supers_note: "Cada Super gasta 1 barra; o Ultimate gasta 3",
        resources: &[Resource::Nenhum, Resource::Bar1, Resource::Bar2, Resource::Bar3],
        situations: CLASSIC_SITUATIONS,
        notation: &notation::XKO,
        has_modern: false,
        modern_label: "",
        modern_notation: &notation::XKO,
    },
    Game {
        id: "bbcf",
        name: "BlazBlue: Central Fiction",
        short: "BBCF",
        available: true,
        cover: "ragna",
        progress_key: "hitconfirm:progress:bbcf",
        reference: "BlazBlue: Central Fiction, combos da wiki Dustloop (data de cada página na página do lutador)",
        supers_title: "Distortion Drives",
        specials_title: "Golpes especiais",
        specials_suffix: " com A, B, C e D",
        supers_note: "Gastam Heat; o último é o Astral Heat, que termina a luta",
        resources: &[Resource::Nenhum, Resource::Heat, Resource::Overdrive],
        situations: CLASSIC_SITUATIONS,
        notation: &notation::BBCF,
        has_modern: false,
        modern_label: "",
        modern_notation: &notation::BBCF,
    },
];

/// Lê o jogo salvo. Id desconhecido ou de jogo ainda não disponível volta como "sem escolha".
pub fn load_game(raw: Option<&str>) -> Option<&'static Game> {
    let id = raw?.trim();
    GAMES.iter().find(|g| g.available && g.id == id)
}
