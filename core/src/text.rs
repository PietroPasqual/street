//! Limpeza do que a pessoa digita ou importa, antes de guardar.

/// Uma linha só, sem caracteres de controle nem os que viram o sentido do texto, com até `max` letras.
pub fn clean_line(text: &str, max: usize) -> String {
    let hidden =
        |c: char| matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}');
    let text: String = text.chars().filter(|&c| !hidden(c)).map(|c| if c.is_control() { ' ' } else { c }).collect();
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    line.chars().take(max).collect::<String>().trim_end().to_owned()
}
