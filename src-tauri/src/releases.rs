//! Abre páginas no navegador padrão: a de downloads, com endereço fixo no código, e os vídeos guardados nas fichas,
//! com o endereço montado a partir do id.
use sf6_core::sheets::video_url;
use sf6_core::version::RELEASES_URL;

pub fn open() -> Result<(), String> {
    launch(RELEASES_URL)
}

pub fn open_video(id: &str, at: Option<u32>) -> Result<(), String> {
    launch(&video_url(id, at).ok_or("esse id não é de um vídeo")?)
}

#[cfg(windows)]
fn launch(url: &str) -> Result<(), String> {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (verb, url) = (wide("open"), wide(url));
    let null = std::ptr::null;
    // SAFETY: os dois textos terminam em zero e vivem até a chamada voltar; os outros ponteiros podem ser nulos.
    let code =
        unsafe { ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), url.as_ptr(), null(), null(), SW_SHOWNORMAL) }
            as isize;
    // o Windows devolve mais de 32 quando deu certo
    if code > 32 { Ok(()) } else { Err(format!("o Windows não abriu o navegador ({code})")) }
}

#[cfg(not(windows))]
fn launch(url: &str) -> Result<(), String> {
    let opener = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    std::process::Command::new(opener)
        .arg(url)
        .status()
        .map_err(|e| e.to_string())
        .and_then(|s| if s.success() { Ok(()) } else { Err(format!("{opener} terminou com {s}")) })
}
