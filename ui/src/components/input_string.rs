use leptos::prelude::*;
use sf6_core::notation::{Motion, MotionPart, Token, TokenKind, motion_name, motions, tokenize_with, word_motion};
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
    // botões do Strive que não são soco nem chute (e dos modos Moderno/NEXUS)
    let own = match value {
        "S" => Some("slash"),
        "H" => Some("heavy"),
        "D" => Some("dust"),
        "SP" => Some("special"),
        "L" => Some("kick cap--l"),
        "M" => Some("punch cap--m"),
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

/// Ponto no círculo de raio `r` (centro na origem) de quem anda com o rumo `deg` girando no sentido dado.
fn on_circle(deg: f64, r: f64, clockwise: bool) -> (f64, f64) {
    let a = (if clockwise { deg - 90.0 } else { deg + 90.0 }).to_radians();
    (r * a.cos(), r * a.sin())
}

fn toward(p: (f64, f64), deg: f64, len: f64) -> (f64, f64) {
    let a = deg.to_radians();
    (p.0 + len * a.cos(), p.1 + len * a.sin())
}

/// Caminho SVG de um giro de `from` a `to` (graus da tela), com a ponta da seta no fim, e a caixa que o contém.
fn arc_path(from: u16, to: u16, clockwise: bool) -> (String, [f64; 4]) {
    const R: f64 = 9.0;
    let sweep = if clockwise { (to + 360 - from) % 360 } else { (from + 360 - to) % 360 };
    let sweep = if sweep == 0 { 360 } else { sweep };
    let (from, to) = (f64::from(from), f64::from(to));
    let p0 = on_circle(from, R, clockwise);
    let p1 = on_circle(to, R, clockwise);
    let tip = toward(p1, to, 2.5);
    let h1 = toward(tip, to + 180.0 - 42.0, 6.0);
    let h2 = toward(tip, to + 180.0 + 42.0, 6.0);
    let mut pts = vec![tip, h1, h2];
    let step = if clockwise { 15.0 } else { -15.0 };
    pts.extend(
        (0..=f64::from(sweep).div_euclid(15.0) as i32).map(|i| on_circle(from + step * f64::from(i), R, clockwise)),
    );
    let pad = 2.2;
    let min_x = pts.iter().map(|p| p.0).fold(f64::MAX, f64::min) - pad;
    let min_y = pts.iter().map(|p| p.1).fold(f64::MAX, f64::min) - pad;
    let max_x = pts.iter().map(|p| p.0).fold(f64::MIN, f64::max) + pad;
    let max_y = pts.iter().map(|p| p.1).fold(f64::MIN, f64::max) + pad;
    let large = u8::from(sweep > 180);
    let flag = u8::from(clockwise);
    let d = format!(
        "M{:.2} {:.2}A{R} {R} 0 {large} {flag} {:.2} {:.2}L{:.2} {:.2}M{:.2} {:.2}L{:.2} {:.2}L{:.2} {:.2}",
        p0.0, p0.1, p1.0, p1.1, tip.0, tip.1, h1.0, h1.1, tip.0, tip.1, h2.0, h2.1
    );
    (d, [min_x, min_y, max_x - min_x, max_y - min_y])
}

fn motion_svg(d: String, view_box: [f64; 4], mirror: bool) -> impl IntoView {
    let [x, y, w, h] = view_box;
    view! {
        <svg
            class="arrow arrow--motion"
            viewBox=format!("{x:.2} {y:.2} {w:.2} {h:.2}")
            aria-hidden="true"
            style=mirror.then_some("transform: scaleX(-1);")
        >
            <path
                d=d
                fill="none"
                stroke="currentColor"
                stroke-width="3.2"
                stroke-linecap="round"
                stroke-linejoin="round"
            />
        </svg>
    }
}

/// Um movimento desenhado inteiro: meia-lua, meia-volta, Shoryuken ou giro.
fn motion_part(part: &MotionPart) -> AnyView {
    let name = motion_name(&part.digits).unwrap_or("Giro");
    let glyph = match &part.motion {
        Motion::Arc { from, to, clockwise } => {
            let (d, vb) = arc_path(*from, *to, *clockwise);
            motion_svg(d, vb, false).into_any()
        }
        // frente, baixo e a diagonal baixo-frente, traçados como o direcional anda
        Motion::Dragon { back } => {
            motion_svg("M3 4h9v7l7 7M13 18h6v-6".into(), [0.5, 1.5, 21.0, 19.0], *back).into_any()
        }
        Motion::Spin { turns } => {
            let (d, vb) = arc_path(0, 315, true);
            let times = (*turns > 1).then(|| view! { <span class="motion__times">{format!("{turns}×")}</span> });
            view! {
                {motion_svg(d, vb, false)}
                {times}
            }
            .into_any()
        }
        Motion::Arrows(arrows) => return arrows_of(arrows).into_any(),
    };
    view! { <span class="motion" title=name>{glyph}</span> }.into_any()
}

fn arrows_of(arrows: &str) -> impl IntoView + use<> {
    arrows
        .chars()
        .map(|ch| match angle(ch) {
            Some(deg) => arrow(deg).into_any(),
            None => view! { <span aria-hidden="true">{ch.to_string()}</span> }.into_any(),
        })
        .collect_view()
}

/// Direção do numpad que tem um movimento inteiro (236, 623, 360...): cada movimento vira um desenho só.
fn motion_direction(parts: &[MotionPart], arrows: &str) -> AnyView {
    let names: Vec<&str> = parts
        .iter()
        .filter(|p| !matches!(p.motion, Motion::Arrows(_)))
        .map(|p| motion_name(&p.digits).unwrap_or("giro"))
        .collect();
    let drawn = parts.iter().map(motion_part).collect_view();
    view! {
        <span class="cap cap--dir">
            <span class="sr">{format!("{arrows} ({})", names.join(", "))}</span>
            {drawn}
        </span>
    }
    .into_any()
}

fn direction(value: &str, arrows: &str) -> AnyView {
    // numpad (só números e colchetes da carga): meia-lua, Shoryuken e giro viram desenho
    if value.chars().all(|c| c.is_ascii_digit() || c == '[' || c == ']') {
        let parts = motions(value);
        if parts.iter().any(|p| !matches!(p.motion, Motion::Arrows(_))) {
            return motion_direction(&parts, arrows);
        }
    }
    let parts = arrows_of(arrows);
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
        // Tekken: qcf, hcb... por extenso viram o desenho da meia-lua no modo de setas
        TokenKind::Text if !numpad => match word_motion(&t.value) {
            Some(part) => motion_direction(&[part], &t.value),
            None => view! { <span class="word">{t.value.clone()}</span> }.into_any(),
        },
        TokenKind::Text => view! { <span class="word">{t.value.clone()}</span> }.into_any(),
    }
}

/// Mostra um comando como botões de fliperama: socos em magenta, chutes em ciano
/// (no Strive, Slash, Heavy Slash e Dust têm cor própria; em Moderno/NEXUS, SP tem cor própria).
#[component]
pub fn InputString(
    #[prop(into)] input: String,
    #[prop(optional)] large: bool,
    #[prop(optional)] modern: bool,
) -> impl IntoView {
    let s = use_app();
    let notation = if modern { s.current_game().modern_notation } else { s.notation() };
    let tokens = tokenize_with(&input, notation);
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
