//! O que muda de um jogo para outro na leitura: o nome dos botões, os atalhos, as teclas de fábrica e o parser.
//! As posições (`Button`) são as mesmas em todos; cada jogo dá a elas o seu nome.
use super::bindings::BINDINGS_KEY;
use super::combo::{Step, parse_combo, parse_combo_for};
use super::direction::{SOCD_KEY, SocdMode};
use super::types::{Button, Control};
use super::{blazblue, granblue, strive, tekken, xko};
use crate::data::Character;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Layout {
    #[default]
    Sf6,
    /// 1 e 2 são os socos, 3 e 4 os chutes.
    Tekken,
    /// P, K, S, H e D.
    Strive,
    /// L, M, H e U (golpe único), mais S (Skill) e T (agarrão).
    Granblue,
    /// L, M e H, mais S1 e S2 (especiais) e T (parceiro).
    Xko,
    /// A, B e C são os golpes, D é o Drive.
    Blazblue,
}

const TEKKEN_CONTROLS: [Control; 20] = [
    Control::Up,
    Control::Down,
    Control::Left,
    Control::Right,
    Control::LP,
    Control::MP,
    Control::LK,
    Control::MK,
    Control::HP,
    Control::HK,
    Control::Parry,
    Control::Impact,
    Control::Side,
    Control::Pause,
    Control::Mode,
    Control::Hide,
    Control::Next,
    Control::Reset,
    Control::Confirm,
    Control::Rhythm,
];

const STRIVE_CONTROLS: [Control; 18] = [
    Control::Up,
    Control::Down,
    Control::Left,
    Control::Right,
    Control::LP,
    Control::LK,
    Control::MP,
    Control::HP,
    Control::HK,
    Control::Parry,
    Control::Side,
    Control::Pause,
    Control::Mode,
    Control::Hide,
    Control::Next,
    Control::Reset,
    Control::Confirm,
    Control::Rhythm,
];

/// Os mesmos do Granblue; no 2XKO o atalho é o Parry.
const XKO_CONTROLS: [Control; 19] = GRANBLUE_CONTROLS;

const BLAZBLUE_CONTROLS: [Control; 18] = [
    Control::Up,
    Control::Down,
    Control::Left,
    Control::Right,
    Control::LP,
    Control::MP,
    Control::HP,
    Control::LK,
    Control::Parry,
    Control::Impact,
    Control::Side,
    Control::Pause,
    Control::Mode,
    Control::Hide,
    Control::Next,
    Control::Reset,
    Control::Confirm,
    Control::Rhythm,
];

const GRANBLUE_CONTROLS: [Control; 19] = [
    Control::Up,
    Control::Down,
    Control::Left,
    Control::Right,
    Control::LP,
    Control::MP,
    Control::HP,
    Control::LK,
    Control::MK,
    Control::HK,
    Control::Parry,
    Control::Side,
    Control::Pause,
    Control::Mode,
    Control::Hide,
    Control::Next,
    Control::Reset,
    Control::Confirm,
    Control::Rhythm,
];

impl Layout {
    pub fn of(game: &str) -> Layout {
        match game {
            "tekken8" => Layout::Tekken,
            "ggst" => Layout::Strive,
            "gbvsr" => Layout::Granblue,
            "2xko" => Layout::Xko,
            "bbcf" => Layout::Blazblue,
            _ => Layout::Sf6,
        }
    }

    /// Os botões do jogo, na ordem do painel ao vivo.
    pub fn buttons(self) -> &'static [Button] {
        match self {
            Layout::Sf6 => &Button::ALL,
            Layout::Tekken => &[Button::LP, Button::MP, Button::LK, Button::MK],
            Layout::Strive => &[Button::LP, Button::LK, Button::MP, Button::HP, Button::HK],
            Layout::Blazblue => &[Button::LP, Button::MP, Button::HP, Button::LK],
            Layout::Granblue | Layout::Xko => &[Button::LP, Button::MP, Button::HP, Button::LK, Button::MK, Button::HK],
        }
    }

    pub fn button(self, b: Button) -> &'static str {
        match (self, b) {
            (Layout::Sf6, b) => b.id(),
            (Layout::Tekken, Button::LP) => "1",
            (Layout::Tekken, Button::MP) => "2",
            (Layout::Tekken, Button::LK) => "3",
            (Layout::Tekken, Button::MK) => "4",
            // não existe no jogo: é como o app guarda o atalho da Rage Art
            (Layout::Tekken, Button::HP | Button::HK) => "Rage Art",
            (Layout::Strive, Button::LP) => "P",
            (Layout::Strive, Button::LK) => "K",
            (Layout::Strive, Button::MP) => "S",
            (Layout::Strive, Button::HP) => "H",
            (Layout::Strive, Button::HK | Button::MK) => "D",
            (Layout::Granblue, Button::LP) => "L",
            (Layout::Granblue, Button::MP) => "M",
            (Layout::Granblue, Button::HP) => "H",
            (Layout::Granblue, Button::LK) => "U",
            (Layout::Granblue, Button::MK) => "S",
            (Layout::Granblue, Button::HK) => "T",
            (Layout::Xko, Button::LP) => "L",
            (Layout::Xko, Button::MP) => "M",
            (Layout::Xko, Button::HP) => "H",
            (Layout::Xko, Button::LK) => "S1",
            (Layout::Xko, Button::MK) => "S2",
            (Layout::Xko, Button::HK) => "T",
            (Layout::Blazblue, Button::LP) => "A",
            (Layout::Blazblue, Button::MP) => "B",
            (Layout::Blazblue, Button::HP) => "C",
            (Layout::Blazblue, Button::LK | Button::MK | Button::HK) => "D",
        }
    }

    /// "1+2" ou "P+K+S", na ordem do jogo.
    pub fn names(self, press: &[Button]) -> String {
        let known = self.buttons().iter().filter(|b| press.contains(b));
        let rest = press.iter().filter(|b| !self.buttons().contains(b));
        known.chain(rest).map(|&b| self.button(b)).collect::<Vec<_>>().join("+")
    }

    /// Os botões que um controle aperta: nos ombros ficam os atalhos que cada jogo tem.
    pub fn presses(self, c: Control) -> &'static [Button] {
        match (self, c) {
            (Layout::Tekken, Control::HP) => &[Button::LP, Button::MP],
            (Layout::Tekken, Control::HK) => &[Button::LK, Button::MK],
            (Layout::Tekken, Control::Parry) => &[Button::MP, Button::LK],
            (Layout::Tekken, Control::Impact) => &[Button::HP],
            (Layout::Strive, Control::Parry) => &[Button::LP, Button::LK, Button::MP],
            (Layout::Strive, Control::MK | Control::Impact) | (Layout::Granblue | Layout::Xko, Control::Impact) => &[],
            (Layout::Granblue, Control::Parry) => &[Button::MP, Button::HP],
            (Layout::Xko, Control::Parry) => &[Button::LP, Button::HP],
            (Layout::Blazblue, Control::Parry) => &[Button::LP, Button::MP, Button::HP],
            (Layout::Blazblue, Control::Impact) => &[Button::LP, Button::MP, Button::HP, Button::LK],
            (Layout::Blazblue, Control::MK | Control::HK) => &[],
            (_, c) => c.buttons(),
        }
    }

    /// Os controles que a calibração mostra.
    pub fn controls(self) -> &'static [Control] {
        match self {
            Layout::Sf6 => &super::bindings::CONTROLS,
            Layout::Tekken => &TEKKEN_CONTROLS,
            Layout::Strive => &STRIVE_CONTROLS,
            Layout::Granblue => &GRANBLUE_CONTROLS,
            Layout::Xko => &XKO_CONTROLS,
            Layout::Blazblue => &BLAZBLUE_CONTROLS,
        }
    }

    /// O nome do controle neste jogo; `None` nas direções e nos atalhos do app, iguais em todos.
    pub fn control(self, c: Control) -> Option<&'static str> {
        Some(match (self, c) {
            (Layout::Tekken, Control::LP) => "1 (soco esquerdo)",
            (Layout::Tekken, Control::MP) => "2 (soco direito)",
            (Layout::Tekken, Control::LK) => "3 (chute esquerdo)",
            (Layout::Tekken, Control::MK) => "4 (chute direito)",
            (Layout::Tekken, Control::HP) => "Atalho 1+2",
            (Layout::Tekken, Control::HK) => "Atalho 3+4",
            (Layout::Tekken, Control::Parry) => "Heat (2+3)",
            (Layout::Tekken, Control::Impact) => "Rage Art",
            (Layout::Strive, Control::LP) => "P (Punch)",
            (Layout::Strive, Control::LK) => "K (Kick)",
            (Layout::Strive, Control::MP) => "S (Slash)",
            (Layout::Strive, Control::HP) => "H (Heavy Slash)",
            (Layout::Strive, Control::HK) => "D (Dust)",
            (Layout::Strive, Control::Parry) => "Roman Cancel (P+K+S)",
            (Layout::Granblue, Control::LP) => "L (fraco)",
            (Layout::Granblue, Control::MP) => "M (médio)",
            (Layout::Granblue, Control::HP) => "H (forte)",
            (Layout::Granblue, Control::LK) => "U (golpe único)",
            (Layout::Granblue, Control::MK) => "S (Skill)",
            (Layout::Granblue, Control::HK) => "T (agarrão)",
            (Layout::Granblue, Control::Parry) => "Raging Strike (M+H)",
            (Layout::Xko, Control::LP) => "L (fraco)",
            (Layout::Xko, Control::MP) => "M (médio)",
            (Layout::Xko, Control::HP) => "H (forte)",
            (Layout::Xko, Control::LK) => "S1 (especial 1)",
            (Layout::Xko, Control::MK) => "S2 (especial 2)",
            (Layout::Xko, Control::HK) => "T (parceiro)",
            (Layout::Xko, Control::Parry) => "Parry (L+H)",
            (Layout::Blazblue, Control::LP) => "A (fraco)",
            (Layout::Blazblue, Control::MP) => "B (médio)",
            (Layout::Blazblue, Control::HP) => "C (forte)",
            (Layout::Blazblue, Control::LK) => "D (Drive)",
            (Layout::Blazblue, Control::Parry) => "Rapid Cancel (A+B+C)",
            (Layout::Blazblue, Control::Impact) => "Overdrive (A+B+C+D)",
            (Layout::Sf6, Control::Parry) => "Drive Parry (MP+MK)",
            (Layout::Sf6, Control::Impact) => "Drive Impact (HP+HK)",
            (Layout::Sf6, Control::LP | Control::MP | Control::HP | Control::LK | Control::MK | Control::HK) => c.id(),
            _ => return None,
        })
    }

    /// A direção como o jogo a escreve: "3" ou "df".
    pub fn dir(self, d: u8) -> String {
        if self != Layout::Tekken {
            return d.to_string();
        }
        match d {
            1 => "db",
            2 => "d",
            3 => "df",
            4 => "b",
            6 => "f",
            7 => "ub",
            8 => "u",
            9 => "uf",
            _ => "n",
        }
        .to_owned()
    }

    /// Cada jogo tem os próprios botões, então cada um guarda a própria calibração.
    pub fn bindings_key(self) -> &'static str {
        match self {
            Layout::Sf6 => BINDINGS_KEY,
            Layout::Tekken => "hitconfirm:bindings:tekken8",
            Layout::Strive => "hitconfirm:bindings:ggst",
            Layout::Granblue => "hitconfirm:bindings:gbvsr",
            Layout::Xko => "hitconfirm:bindings:2xko",
            Layout::Blazblue => "hitconfirm:bindings:bbcf",
        }
    }

    pub fn socd_key(self) -> &'static str {
        match self {
            Layout::Sf6 => SOCD_KEY,
            Layout::Tekken => "hitconfirm:socd:tekken8",
            Layout::Strive => "hitconfirm:socd:ggst",
            Layout::Granblue => "hitconfirm:socd:gbvsr",
            Layout::Xko => "hitconfirm:socd:2xko",
            Layout::Blazblue => "hitconfirm:socd:bbcf",
        }
    }

    /// Cima e baixo juntos: no Strive o padrão é cima; nos outros, neutro.
    pub fn load_socd(self, raw: Option<&str>) -> SocdMode {
        match raw {
            None if self == Layout::Strive => SocdMode::UpPriority,
            raw => SocdMode::load(raw),
        }
    }

    /// Os passos de um combo do lutador.
    pub fn parse(self, fighter: &Character, input: &str) -> Vec<Step> {
        match self {
            Layout::Sf6 => parse_combo_for(fighter, input),
            // o comando simples de cada golpe muda de um lutador para outro
            Layout::Granblue => granblue::parse(Some(&fighter.id), input),
            // e no 2XKO a direção só importa se o campeão tem outro golpe nela
            Layout::Xko => xko::parse(Some(fighter), input),
            Layout::Blazblue => blazblue::parse(Some(fighter), input),
            _ => self.parse_plain(input),
        }
    }

    /// O mesmo, sem lutador: movimentos soltos e combos próprios.
    pub fn parse_plain(self, input: &str) -> Vec<Step> {
        match self {
            Layout::Sf6 => parse_combo(input),
            Layout::Tekken => tekken::parse(input),
            Layout::Strive => strive::parse(input),
            Layout::Granblue => granblue::parse(None, input),
            Layout::Xko => xko::parse(None, input),
            Layout::Blazblue => blazblue::parse(None, input),
        }
    }
}
