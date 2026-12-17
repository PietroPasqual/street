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
        reference: "Street Fighter 6, Temporada 3",
        supers_title: "Super Arts",
        specials_suffix: " no controle Clássico",
        supers_note: "Gastam a barra de Super",
        resources: &[Resource::Nenhum, Resource::Drive, Resource::Super],
        notation: &notation::SF6,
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
        reads_inputs: false,
    },
    Game {
        id: "ggst",
        name: "Guilty Gear -Strive-",
        color: "#d9342b",
        available: true,
        cover: "sol",
        progress_key: "hitconfirm:progress:ggst",
        reference: "Guilty Gear -Strive-, combos da wiki Dustloop (versão na página de cada lutador)",
        supers_title: "Overdrives",
        specials_suffix: "",
        supers_note: "Gastam metade da Tensão",
        resources: &[Resource::Nenhum, Resource::Tension],
        notation: &notation::GGST,
        reads_inputs: false,
    },
];

/// Lê o jogo salvo. Id desconhecido ou de jogo ainda não disponível volta como "sem escolha".
pub fn load_game(raw: Option<&str>) -> Option<&'static Game> {
    let id = raw?.trim();
    GAMES.iter().find(|g| g.available && g.id == id)
}
