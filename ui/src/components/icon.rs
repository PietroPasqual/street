use leptos::prelude::*;

/// Ícones de traço do menu e dos atalhos, desenhados aqui (sem pacote de ícones).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconName {
    Home,
    Pad,
    Fighter,
    Combos,
    Target,
    Star,
    Warning,
    Search,
    Note,
    Swap,
    Next,
    Reset,
    Sound,
    /// O metrônomo.
    Rhythm,
    /// O cursor: os cliques passam para o jogo.
    Through,
    Expand,
    /// Parar de gravar.
    Stop,
    // os da barra da janela
    Fullscreen,
    Shrink,
    Minimize,
    Maximize,
    Restore,
    Close,
}

impl IconName {
    /// Desenho fixo em texto: sai mais leve no WASM do que montar cada forma pela macro `view!`.
    fn shape(self) -> &'static str {
        match self {
            IconName::Home => r#"<path d="M3.5 10.5 12 3.5l8.5 7V20a1 1 0 0 1-1 1H15v-6H9v6H4.5a1 1 0 0 1-1-1z"/>"#,
            IconName::Pad => concat!(
                r#"<path d="M7.5 7h9a4.5 4.5 0 0 1 4.4 5.4l-.9 4.4a2.3 2.3 0 0 1-3.9 1.1L14 15.8h-4l-2.1 2.1A2.3 2.3 0 0 1 4 16.8l-.9-4.4A4.5 4.5 0 0 1 7.5 7z"/>"#,
                r#"<path d="M8 9.8v3.4M6.3 11.5h3.4"/>"#,
                r#"<circle cx="15.3" cy="10.6" r=".9" fill="currentColor" stroke="none"/>"#,
                r#"<circle cx="17.4" cy="12.6" r=".9" fill="currentColor" stroke="none"/>"#,
            ),
            IconName::Fighter => r#"<circle cx="12" cy="7.5" r="3.5"/><path d="M5 20.5v-.8a7 7 0 0 1 14 0v.8"/>"#,
            IconName::Combos => r#"<path d="M13.5 2.5 5 13.5h6.2l-1 8 8.5-11h-6.2z"/>"#,
            IconName::Star => {
                r#"<path d="m12 3.2 2.7 5.6 6.1.8-4.5 4.2 1.1 6.1L12 17l-5.4 2.9 1.1-6.1-4.5-4.2 6.1-.8z"/>"#
            }
            IconName::Warning => concat!(
                r#"<path d="M12 4 2.8 20h18.4z"/><path d="M12 10v4.6"/>"#,
                r#"<circle cx="12" cy="17.3" r=".9" fill="currentColor" stroke="none"/>"#,
            ),
            IconName::Search => r#"<circle cx="10.5" cy="10.5" r="6.5"/><path d="m15.4 15.4 5.1 5.1"/>"#,
            IconName::Note => {
                r#"<path d="M5 3.5h9.5L19 8v12.5H5z"/><path d="M14.5 3.5V8H19M8.5 12.5h7M8.5 16.5h4.5"/>"#
            }
            IconName::Swap => r#"<path d="M4 8.5h15M15 4.5l4 4-4 4M20 15.5H5M9 11.5l-4 4 4 4"/>"#,
            IconName::Next => r#"<path d="m5.5 5 9 7-9 7zM18.5 5v14"/>"#,
            IconName::Reset => r#"<path d="M4.5 12a7.5 7.5 0 1 0 2.4-5.5M4 4v4.5h4.5"/>"#,
            IconName::Sound => {
                r#"<path d="M4 9.5h3.5L12.5 5v14l-5-4.5H4zM16 9.2a4 4 0 0 1 0 5.6M18.6 6.6a7.6 7.6 0 0 1 0 10.8"/>"#
            }
            IconName::Rhythm => r#"<path d="M9 3.5h6l3.5 17h-13zM7 15.5h10M12 15.5l6-9.5"/>"#,
            IconName::Through => r#"<path d="m6 3.5 12.5 8-5.6 1.3-2.6 5.4z"/><path d="m14.5 15.5 3.5 5"/>"#,
            IconName::Stop => r#"<rect x="6" y="6" width="12" height="12" rx="1.5"/>"#,
            IconName::Expand => r#"<path d="M9 4H4v5M15 4h5v5M9 20H4v-5M15 20h5v-5"/>"#,
            IconName::Fullscreen => r#"<path d="M14 4h6v6M20 4l-7 7M10 20H4v-6M4 20l7-7"/>"#,
            IconName::Shrink => r#"<path d="M20 10.5h-6.5V4M13.5 10.5l7-7M4 13.5h6.5V20M10.5 13.5l-7 7"/>"#,
            IconName::Minimize => r#"<path d="M5 17.5h14"/>"#,
            // o canto cortado dos cartões do app
            IconName::Maximize => r#"<path d="M5 5h10.5L19 8.5V19H8.5L5 15.5z"/>"#,
            IconName::Restore => r#"<path d="M8.5 8.5v-4h8L20 8v7.5h-4M4 8.5h8.5L16 12v8.5H7.5L4 17z"/>"#,
            IconName::Close => r#"<path d="m6 6 12 12M18 6 6 18"/>"#,
            IconName::Target => concat!(
                r#"<circle cx="12" cy="12" r="8.5"/><circle cx="12" cy="12" r="4.5"/>"#,
                r#"<circle cx="12" cy="12" r="1" fill="currentColor" stroke="none"/>"#,
            ),
        }
    }
}

#[component]
pub fn Icon(name: IconName) -> impl IntoView {
    view! {
        <svg
            class="icon"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.7"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
            inner_html=name.shape()
        ></svg>
    }
}

/// Visto que se desenha sozinho ao aparecer, como um risco de caneta (`pathLength` deixa o traço medindo 1).
#[component]
pub fn Tick() -> impl IntoView {
    view! {
        <svg class="tick" viewBox="0 0 24 24" aria-hidden="true">
            <path d="M4.5 12.8 9.6 18 19.5 6.6" pathLength="1" />
        </svg>
    }
}

/// Desenho da marca Hit Confirm: botão de fliperama visto de cima, cortado na diagonal,
/// metade P1 e metade P2, nas cores do jogo. O ícone do app (`src-tauri/icons`) usa o mesmo desenho em magenta e ciano.
pub const BRAND_SVG: &str = concat!(
    r##"<circle cx="16" cy="16" r="14" fill="var(--side-1)"/>"##,
    r##"<path d="M25.9 6.1A14 14 0 0 1 6.1 25.9z" fill="var(--side-2)"/>"##,
    r##"<path d="M27.5 4.5 4.5 27.5" stroke="var(--bg-canvas)" stroke-width="2.4"/>"##,
    r##"<circle cx="16" cy="16" r="8.5" fill="none" stroke="var(--white)" stroke-opacity=".45" stroke-width="1.6"/>"##,
);

#[component]
pub fn BrandMark() -> impl IntoView {
    view! { <svg class="brand__mark" viewBox="0 0 32 32" aria-hidden="true" inner_html=BRAND_SVG></svg> }
}
