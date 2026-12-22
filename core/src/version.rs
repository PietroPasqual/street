//! Aviso de versão nova: compara a versão do app com a última publicada no GitHub.
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const UPDATE_KEY: &str = "hitconfirm:versao";
/// De onde a interface lê a última versão publicada.
pub const LATEST_URL: &str = "https://api.github.com/repos/PietroPasqual/street/releases/latest";

/// A página de downloads. É fixa: a casca nunca abre um endereço que veio da rede.
pub const RELEASES_URL: &str = "https://github.com/PietroPasqual/street/releases/latest";

/// O que ficou da última consulta.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Updates {
    /// Desligado pela pessoa: não consulta nada.
    pub off: bool,
    /// Dia da última consulta, desde 01/01/1970.
    pub day: Option<i32>,
    /// A última versão publicada, ex.: "0.4.0".
    pub latest: Option<String>,
}

fn parts(version: &str) -> Option<[u32; 3]> {
    let mut numbers = version.split('.').map(|n| n.parse::<u32>().ok());
    let out = [numbers.next()??, numbers.next()??, numbers.next()??];
    numbers.next().is_none().then_some(out)
}

impl Updates {
    pub fn load(raw: Option<&str>) -> Self {
        raw.and_then(|r| serde_json::from_str(r).ok()).unwrap_or_default()
    }

    pub fn save(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Uma consulta por dia basta.
    pub fn due(&self, today: i32) -> bool {
        !self.off && self.day != Some(today)
    }

    /// A versão publicada, se for mais nova que `current`.
    pub fn newer(&self, current: &str) -> Option<&str> {
        let latest = self.latest.as_deref().filter(|_| !self.off)?;
        (parts(latest)? > parts(current)?).then_some(latest)
    }
}

/// A versão na resposta do GitHub: a etiqueta `v0.4.0` vira "0.4.0".
pub fn read_latest(body: &str) -> Option<String> {
    let release: Value = serde_json::from_str(body).ok()?;
    let version = release.get("tag_name")?.as_str()?.trim_start_matches('v');
    parts(version).map(|_| version.to_owned())
}
