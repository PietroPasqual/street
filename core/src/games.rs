//! Jogos de luta que o app conhece. Só os disponíveis podem ser escolhidos; os outros aparecem como "em breve".

/// Chave do localStorage com o id do jogo escolhido.
pub const GAME_KEY: &str = "hitconfirm:jogo";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Game {
    pub id: &'static str,
    pub name: &'static str,
    /// Cor do cartão do jogo na tela de escolha.
    pub color: &'static str,
    pub available: bool,
}

pub const GAMES: [Game; 3] = [
    Game { id: "sf6", name: "Street Fighter 6", color: "#ff3d8b", available: true },
    Game { id: "tekken8", name: "Tekken 8", color: "#f0a020", available: false },
    Game { id: "ggst", name: "Guilty Gear -Strive-", color: "#d9342b", available: false },
];

/// Lê o jogo salvo. Id desconhecido ou de jogo ainda não disponível volta como "sem escolha".
pub fn load_game(raw: Option<&str>) -> Option<&'static Game> {
    let id = raw?.trim();
    GAMES.iter().find(|g| g.available && g.id == id)
}
