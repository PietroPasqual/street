//! Busca da paleta de comandos (Ctrl+K).
use crate::data::normalize;

/// Quanto um texto combina com o que foi digitado: 0 é o melhor, `None` não combina.
/// Cada palavra digitada precisa aparecer; começo de palavra vale mais que o meio dela.
pub fn score(query: &str, text: &str) -> Option<u32> {
    let whole = normalize(text);
    if whole.starts_with(&normalize(query)) {
        return Some(0);
    }
    let words: Vec<String> = text.split_whitespace().map(normalize).collect();
    query.split_whitespace().map(normalize).filter(|t| !t.is_empty()).try_fold(0, |total, term| {
        if words.iter().any(|w| w.starts_with(&term)) {
            Some(total + 1)
        } else {
            whole.contains(&term).then_some(total + 2)
        }
    })
}

/// Como [`score`], olhando também os outros nomes do item, que valem um pouco menos que o título.
pub fn score_with_aliases(query: &str, label: &str, aliases: &str) -> Option<u32> {
    let direct = score(query, label);
    let any = score(query, &format!("{label} {aliases}")).map(|s| s + 1);
    direct.into_iter().chain(any).min()
}
