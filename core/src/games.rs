//! Jogos de luta que o app conhece. Só os disponíveis podem ser escolhidos; os outros aparecem como "em breve".
use crate::data::Resource;
use crate::notation::{self, Notation};

/// Chave do localStorage com o id do jogo escolhido.
pub const GAME_KEY: &str = "hitconfirm:jogo";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Game {
    pub id: &'static str,
    pub name: &'static str,
    /// Cor do cartão do jogo na tela de escolha.
    pub color: &'static str,
    pub available: bool,
    /// Lutador do retrato no cartão do jogo.
    pub cover: &'static str,
    /// Chave do progresso deste jogo no localStorage.
    pub progress_key: &'static str,
    /// Fonte do conteúdo, no rodapé do menu.
    pub reference: &'static str,
    /// Título dos golpes de barra cheia na página do lutador.
    pub supers_title: &'static str,
    /// Complemento da legenda da tabela de especiais.
    pub specials_suffix: &'static str,
    /// Legenda da tabela de supers na página do lutador.
    pub supers_note: &'static str,
    /// Recursos que os combos deste jogo gastam, na ordem do filtro.
    pub resources: &'static [Resource],
    pub notation: &'static Notation,
    /// O jogo tem esquema de controle simplificado (Moderno no SF6, NEXUS no Strive).
    pub has_modern: bool,
    /// Rótulo do controle simplificado (ex.: "Moderno", "NEXUS").
    pub modern_label: &'static str,
    pub modern_notation: &'static Notation,
    /// O Treino lê teclado, controle e hitbox neste jogo.
    pub reads_inputs: bool,
}

pub const GAMES: [Game; 3] = [
    Game {
        id: "sf6",
        name: "Street Fighter 6",
        color: "#ff3d8b",
        available: true,
        cover: "ryu",
        progress_key: "sf6guia:progress",
        reference: "Street Fighter 6, Temporada 4 (17/12/2026)",
        supers_title: "Super Arts",
        specials_suffix: " no controle Clássico",
        supers_note: "Gastam a barra de Super",
        resources: &[Resource::Nenhum, Resource::Drive, Resource::Super],
        notation: &notation::SF6,
        has_modern: true,
        modern_label: "Moderno",
        modern_notation: &notation::SF6_MODERN,
        reads_inputs: true,
    },
    Game {
        id: "tekken8",
        name: "Tekken 8",
        color: "#f0a020",
        available: false,
        cover: "",
        progress_key: "",
        reference: "",
        supers_title: "",
        specials_suffix: "",
        supers_note: "",
        resources: &[],
        notation: &notation::SF6,
        has_modern: false,
        modern_label: "",
        modern_notation: &notation::SF6,
        reads_inputs: false,
    },
    Game {
        id: "ggst",
        name: "Guilty Gear -Strive-",
        color: "#d9342b",
        available: true,
        cover: "sol",
        progress_key: "hitconfirm:progress:ggst",
        reference: "Guilty Gear -Strive-, Ver. 2.04 (Battle 5.04) — combos da wiki Dustloop",
        supers_title: "Overdrives",
        specials_suffix: " no controle Clássico",
        supers_note: "Gastam metade da Tensão",
        resources: &[Resource::Nenhum, Resource::Tension],
        notation: &notation::GGST,
        has_modern: true,
        modern_label: "NEXUS",
        modern_notation: &notation::GGST_NEXUS,
        reads_inputs: false,
    },
];

/// Lê o jogo salvo. Id desconhecido ou de jogo ainda não disponível volta como "sem escolha".
pub fn load_game(raw: Option<&str>) -> Option<&'static Game> {
    let id = raw?.trim();
    GAMES.iter().find(|g| g.available && g.id == id)
}
