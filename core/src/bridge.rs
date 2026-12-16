//! Regras para o que a interface pode pedir à casca desktop.

/// No máximo isso de teclas para o leitor global: a calibração nunca passa de algumas dezenas.
pub const MAX_CODES: usize = 48;

/// Só nomes de tecla (KeyA, Digit1, F2...) e poucos.
pub fn valid_codes(codes: &[String]) -> bool {
    codes.len() <= MAX_CODES
        && codes.iter().all(|c| (1..=31).contains(&c.len()) && c.bytes().all(|b| b.is_ascii_alphanumeric()))
}
