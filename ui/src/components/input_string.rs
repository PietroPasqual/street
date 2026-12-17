use leptos::prelude::*;
use sf6_core::notation::{Token, TokenKind, tokenize_with};
use sf6_core::progress::NotationMode;

use crate::state::use_app;

fn button_class(value: &str) -> String {
    // Tekken: 1 e 2 são socos, 3 e 4 chutes; o membro esquerdo leva o miolo escuro, o direito o miolo cheio
    if value.starts_with(|c: char| c.is_ascii_digit()) {
        let punches = value.contains('1') || value.contains('2');
        let kicks = value.contains('3') || value.contains('4');
        let kind = if kicks && !punches { "kick" } else { "punch" };
        let strength = match value {
            "1" | "3" => "l",
            "2" | "4" => "h",
            _ => "any",
        };
        return format!("cap cap--btn cap--{kind} cap--{strength}");
    }
    // botões do Strive que não são soco nem chute
    let own = match value {
        "S" => Some("slash"),
        "H" => Some("heavy"),
        "D" => Some("dust"),
        _ => None,
    };
    if let Some(kind) = own {
        return format!("cap cap--btn cap--{kind}");
    }
    let kind = if value.ends_with('K') { "kick" } else { "punch" };
    let b = value.as_bytes();
    let strength =
        if b.len() == 2 && b[0] != b[1] { (b[0] as char).to_ascii_lowercase().to_string() } else { "any".into() };
    format!("cap cap--btn cap--{kind} cap--{strength}")
}

/// Ângulo da seta desenhada a partir do glifo (o mesmo para a notação numérica e a do Tekken).
fn angle(glyph: char) -> Option<u16> {
    Some(match glyph {
        '→' => 0,
        '↘' => 45,
        '↓' => 90,
        '↙' => 135,
        '←' => 180,
        '↖' => 225,
        '↑' => 270,
        '↗' => 315,
        _ => return None,
    })
}

/// Seta desenhada: os glifos de seta variam de fonte para fonte.
fn arrow(deg: u16) -> impl IntoView {
    view! {
        <svg class="arrow" viewBox="0 0 24 24" aria-hidden="true" style=format!("transform: rotate({deg}deg);")>
            <path
                d="M3 12h15M12 5l7 7-7 7"
                fill="none"
                stroke="currentColor"
                stroke-width="3.2"
                stroke-linecap="round"
                stroke-linejoin="round"
            />
        </svg>
    }
}

fn direction(value: &str, arrows: &str) -> AnyView {
    if value == "360" || value == "720" {
        return view! { <span class="cap cap--dir">{arrows.to_string()}</span> }.into_any();
    }
    let parts = arrows
        .chars()
        .map(|ch| match angle(ch) {
            Some(deg) => arrow(deg).into_any(),
            None => view! { <span aria-hidden="true">{ch.to_string()}</span> }.into_any(),
        })
        .collect_view();
    // Tekken: direção em maiúscula é segurada
    let held = value.chars().any(|c| c.is_ascii_uppercase());
    view! {
        <span class="cap cap--dir" class:cap--hold=held title=held.then_some("Segure")>
            <span class="sr">{arrows.to_string()}</span>
            {parts}
        </span>
    }
    .into_any()
}

fn render(t: &Token, numpad: bool) -> AnyView {
    match t.kind {
        TokenKind::Dir if t.arrow.is_empty() => ().into_any(),
        TokenKind::Dir if numpad => view! { <span class="cap cap--dir">{t.value.clone()}</span> }.into_any(),
        TokenKind::Dir => direction(&t.value, &t.arrow),
        TokenKind::Button => view! { <span class=button_class(&t.value)>{t.value.clone()}</span> }.into_any(),
        TokenKind::Sep => view! { <span class="sep">{t.value.clone()}</span> }.into_any(),
        TokenKind::Text => view! { <span class="word">{t.value.clone()}</span> }.into_any(),
    }
}

/// Mostra um comando como botões de fliperama: socos em magenta, chutes em ciano
/// (no Strive, Slash, Heavy Slash e Dust têm cor própria).
#[component]
pub fn InputString(#[prop(into)] input: String, #[prop(optional)] large: bool) -> impl IntoView {
    let s = use_app();
    let tokens = tokenize_with(&input, s.notation());
    let numpad = move || s.progress.with(|p| p.notation == NotationMode::Numpad);
    view! {
        <span class=if large { "input input--large" } else { "input" }>
            {move || {
                let np = numpad();
                tokens.iter().map(|t| render(t, np)).collect_view()
            }}
        </span>
    }
}
