use leptos::prelude::*;
use sf6_core::data::{Character, Content};
use sf6_core::input::bindings::Bindings;
use sf6_core::input::combo::super_input;
use sf6_core::input::device::{Device, any_of, motion_after, presses};
use sf6_core::input::layout::Layout;
use sf6_core::notation::{
    Motion, MotionPart, Notation, Token, TokenKind, WordTone, arrow_for, motion_name, motions, tokenize_with,
    word_motion,
};
use sf6_core::progress::NotationMode;

use crate::state::use_app;

fn button_class(value: &str) -> String {
    // Tekken: 1 e 2 são socos, 3 e 4 chutes; cada um dos quatro membros tem a sua cor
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
    // botões do Strive e do Granblue que não são soco nem chute (e dos modos Moderno/NEXUS)
    let own = match value {
        "S" => Some("slash"),
        "H" => Some("heavy"),
        "D" | "U" => Some("dust"),
        "SP" => Some("special"),
        "L" => Some("kick cap--l"),
        "M" => Some("punch cap--m"),
        // 2XKO: os dois especiais e o parceiro
        "S1" => Some("kick cap--any"),
        "S2" => Some("kick cap--h"),
        // BlazBlue: A, B e C são as três forças; o D é o Drive
        "A" => Some("punch cap--l"),
        "B" => Some("punch cap--m"),
        "C" => Some("punch cap--h"),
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
pub fn arrow(deg: u16) -> impl IntoView {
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
    view! { <span class="motion" data-tip=name>{glyph}</span> }.into_any()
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
    // carga (`[4]6`): a direção segurada numa tecla e, na outra, a que dispara o golpe
    if let Some((held, rest)) = value.strip_prefix('[').and_then(|v| v.split_once(']')) {
        let glyphs = |digits: &str| digits.chars().map(arrow_for).collect::<String>();
        let after = (!rest.is_empty()).then(|| direction(rest, &glyphs(rest)));
        return view! {
            {arrow_cap(&glyphs(held), true)}
            {after}
        }
        .into_any();
    }
    // numpad: meia-lua, Shoryuken e giro viram desenho
    if value.chars().all(|c| c.is_ascii_digit()) {
        let parts = motions(value);
        if parts.iter().any(|p| !matches!(p.motion, Motion::Arrows(_))) {
            return motion_direction(&parts, arrows);
        }
    }
    // Tekken: direção em maiúscula é segurada
    arrow_cap(arrows, value.chars().any(|c| c.is_ascii_uppercase()))
}

fn arrow_cap(arrows: &str, held: bool) -> AnyView {
    let spoken = if held { format!("segure {arrows}") } else { arrows.to_owned() };
    view! {
        <span class="cap cap--dir" class:cap--hold=held data-tip=held.then_some("Segure")>
            <span class="sr">{spoken}</span>
            {arrows_of(arrows)}
        </span>
    }
    .into_any()
}

/// O que o modo Botões precisa saber para trocar a sigla pelo botão.
#[derive(Clone, Copy)]
struct Pad<'a> {
    layout: Layout,
    simplified: bool,
    device: Device,
    bindings: &'a Bindings,
    /// De quem é o combo, para escrever o comando dos Supers.
    fighter: Option<&'static Character>,
}

/// O que `render` precisa saber além do pedaço: o modo escolhido e as regras do jogo.
struct Drawing<'a> {
    numpad: bool,
    /// `Some` só no modo Botões.
    pad: Option<Pad<'a>>,
    notation: &'static Notation,
    content: &'static Content,
}

/// Os quatro símbolos do PlayStation, desenhados: (traço, nome para o leitor de tela).
fn symbol(name: &str) -> Option<(&'static str, &'static str)> {
    Some(match name {
        "✕" => ("M5 5l14 14M19 5L5 19", "xis"),
        "○" => ("M12 4a8 8 0 1 0 0 16a8 8 0 1 0 0-16z", "círculo"),
        "□" => ("M5 5h14v14H5z", "quadrado"),
        "△" => ("M12 4l9 15.5H3z", "triângulo"),
        _ => return None,
    })
}

/// A sigla `value` como os botões do aparelho; `None` quando ela fica como está.
fn device_buttons(value: &str, pad: Pad, held: bool) -> Option<AnyView> {
    let list = presses(pad.layout, pad.simplified, pad.device, pad.bindings, value)?;
    let alone = list.is_empty();
    let any = any_of(pad.layout, value);
    let title = any.map_or_else(|| value.to_owned(), |what| format!("{value}: {what}"));
    let caps = list
        .into_iter()
        .enumerate()
        .map(|(i, press)| {
            let color = match value {
                "DI" | "DP" | "DR" | "DRC" | "RC" | "RRC" | "YRC" | "PRC" | "BRC" | "RS" | "HB!" => "cap cap--btn cap--drive".to_owned(),
                "Auto" | "dash" | "microdash" | "dc" | "adc" => "cap cap--btn".to_owned(),
                // um soco qualquer não tem a cor de uma força
                _ if any.is_some() => button_class(value),
                _ => button_class(&press.button),
            };
            let drawn = symbol(&press.name);
            // os de face são redondos; ombro, gatilho e tecla têm canto reto
            let round = pad.device != Device::Keyboard && press.name.chars().count() == 1;
            let shape = if round { "cap--face" } else { "cap--flat" };
            let face = match drawn {
                Some((d, spoken)) => view! {
                    <span class="sr">{spoken}</span>
                    <svg class="cap__symbol" viewBox="0 0 24 24" aria-hidden="true">
                        <path d=d fill="none" stroke="currentColor" stroke-width="3" stroke-linejoin="round" stroke-linecap="round" />
                    </svg>
                }
                .into_any(),
                None => press.name.into_any(),
            };
            view! {
                {(i > 0).then(|| view! { <span class="chord__plus">"+"</span> })}
                <span class=format!("{color} {shape}") class:cap--hold=held>{face}</span>
            }
        })
        .collect_view();
    let motion = motion_after(pad.layout, value).map(|digits| {
        view! {
            {(!alone).then(|| view! { <span class="chord__plus">"+"</span> })}
            {arrow_cap(&digits.chars().map(arrow_for).collect::<String>(), false)}
        }
    });
    let title = if held { format!("Segure {title}") } else { title };
    Some(
        view! {
            <span class="chord" data-tip=title.clone()>
                <span class="sr">{format!("{title}, ")}</span>
                {caps}
                {motion}
            </span>
        }
        .into_any(),
    )
}

/// Um Super escrito pelo nome (`SA3`), como o comando do lutador nos botões do aparelho.
fn device_super(value: &str, pad: Pad, d: &Drawing) -> Option<AnyView> {
    if pad.layout != Layout::Sf6 || pad.simplified || d.notation.word_tone(value) != WordTone::Super {
        return None;
    }
    let input = super_input(pad.fighter?, value)?;
    let title = format!("{value}: {input}");
    let caps = render_all(&tokenize_with(&input, d.notation), d);
    Some(
        view! { <span class="chord" data-tip=title><span class="sr">{format!("{value}, ")}</span>{caps}</span> }
            .into_any(),
    )
}

fn word(value: &str, d: &Drawing) -> AnyView {
    let class = match d.notation.word_tone(value) {
        WordTone::Plain => "word",
        WordTone::Drive => "word word--drive",
        WordTone::Super => "word word--super",
        WordTone::Counter => "word word--counter",
        WordTone::Delay => "word word--delay",
    };
    let title = d.content.explain(value).map(str::to_owned);
    view! { <span class=class data-tip=title>{value.to_owned()}</span> }.into_any()
}

/// A ligação é desenhada pelo CSS, mas o sinal da comunidade continua no texto (selecionar e copiar leva junto).
fn joint(sep: &str, d: &Drawing) -> AnyView {
    let link = d.notation.link(sep);
    view! {
        <span class=format!("joint joint--{}", link.id()) role="img" aria-label=link.label() data-tip=link.meaning()>
            {sep.to_owned()}
        </span>
    }
    .into_any()
}

fn render(t: &Token, d: &Drawing) -> AnyView {
    if let Some(pad) = d.pad
        && matches!(t.kind, TokenKind::Button | TokenKind::Text)
        && let Some(drawn) = device_buttons(&t.value, pad, false).or_else(|| device_super(&t.value, pad, d))
    {
        // o tamanho do dash não está no botão
        let short = (t.value == "microdash").then(|| word(&t.value, d));
        return view! {
            {short}
            {drawn}
        }
        .into_any();
    }
    match t.kind {
        TokenKind::Dir if t.arrow.is_empty() => ().into_any(),
        TokenKind::Dir if d.numpad => view! { <span class="cap cap--dir">{t.value.clone()}</span> }.into_any(),
        TokenKind::Dir => direction(&t.value, &t.arrow),
        TokenKind::Button => view! { <span class=button_class(&t.value)>{t.value.clone()}</span> }.into_any(),
        TokenKind::Sep => joint(&t.value, d),
        // Tekken: qcf, hcb... por extenso viram o desenho da meia-lua no modo de setas
        TokenKind::Text if !d.numpad => match word_motion(&t.value) {
            Some(part) => motion_direction(&[part], &t.value),
            None => word(&t.value, d),
        },
        TokenKind::Text => word(&t.value, d),
    }
}

fn render_all(tokens: &[Token], d: &Drawing) -> Vec<AnyView> {
    let mut out = Vec::with_capacity(tokens.len());
    let mut rest = tokens;
    while let Some(t) = rest.first() {
        // Strive: `[S]` é o botão segurado
        if let [open, button, close, after @ ..] = rest
            && !d.numpad
            && (open.value.as_str(), button.kind, close.value.as_str()) == ("[", TokenKind::Button, "]")
        {
            let drawn = d.pad.and_then(|pad| device_buttons(&button.value, pad, true));
            out.push(drawn.unwrap_or_else(|| held_button(&button.value)));
            rest = after;
            continue;
        }
        out.push(render(t, d));
        rest = &rest[1..];
    }
    out
}

fn held_button(value: &str) -> AnyView {
    view! {
        <span class=format!("{} cap--hold", button_class(value)) data-tip="Segure">
            <span class="sr">"segure "</span>
            {value.to_owned()}
        </span>
    }
    .into_any()
}

/// Mostra um comando como teclas de fliperama: cada força (SF6), membro (Tekken) ou botão (Strive) tem a sua cor,
/// socos são redondos, chutes têm canto reto e as direções ficam em grafite. No modo Botões, a sigla dá lugar ao botão
/// do aparelho escolhido, na mesma cor.
#[component]
pub fn InputString(
    #[prop(into)] input: String,
    #[prop(optional)] large: bool,
    #[prop(optional)] modern: bool,
    /// De quem é o combo; sem isso, vale quem está na tela.
    #[prop(optional_no_strip)]
    fighter: Option<&'static Character>,
) -> impl IntoView {
    let s = use_app();
    let notation = if modern { s.current_game().modern_notation } else { s.notation() };
    let content = s.content();
    let tokens = tokenize_with(&input, notation);
    let layout = s.layout();
    let draw = move || {
        let (mode, device) = s.progress.with(|p| (p.notation, p.device.unwrap_or_default()));
        let with = |pad: Option<Pad>| {
            render_all(&tokens, &Drawing { numpad: mode == NotationMode::Numpad, pad, notation, content })
        };
        if mode == NotationMode::Buttons {
            let fighter = fighter.or_else(|| s.in_view.get().map(|v| v.fighter));
            s.keys.with(|bindings| with(Some(Pad { layout, simplified: modern, device, bindings, fighter })))
        } else {
            with(None)
        }
    };
    view! {
        <span class=if large { "input input--large" } else { "input" }>
            {draw}
        </span>
    }
}
