//! Traduz as teclas do leitor global para os nomes do navegador (`KeyboardEvent.code`),
//! para que a calibração feita na janela valha também com o jogo em foco.

/// Nome de tecla do `rdev` (Linux/macOS) → `KeyboardEvent.code`.
pub fn dom_code(rdev_name: &str) -> Option<String> {
    let fixed = match rdev_name {
        "Alt" => "AltLeft",
        "AltGr" => "AltRight",
        "Return" => "Enter",
        "UpArrow" => "ArrowUp",
        "DownArrow" => "ArrowDown",
        "LeftArrow" => "ArrowLeft",
        "RightArrow" => "ArrowRight",
        "SemiColon" => "Semicolon",
        "BackQuote" => "Backquote",
        "BackSlash" => "Backslash",
        "Dot" => "Period",
        "LeftBracket" => "BracketLeft",
        "RightBracket" => "BracketRight",
        "KpReturn" => "NumpadEnter",
        "KpMinus" => "NumpadSubtract",
        "KpPlus" => "NumpadAdd",
        "KpMultiply" => "NumpadMultiply",
        "KpDivide" => "NumpadDivide",
        "KpDelete" => "NumpadDecimal",
        "Escape" | "Space" | "Tab" | "CapsLock" | "Backspace" | "Delete" | "Insert" | "Home" | "End" | "PageUp"
        | "PageDown" | "PrintScreen" | "ScrollLock" | "Pause" | "NumLock" | "ShiftLeft" | "ShiftRight"
        | "ControlLeft" | "ControlRight" | "MetaLeft" | "MetaRight" | "Minus" | "Equal" | "Quote" | "Comma"
        | "Slash" | "IntlBackslash" | "IntlRo" | "NumpadComma" | "ContextMenu" => rdev_name,
        _ => "",
    };
    if !fixed.is_empty() {
        return Some(fixed.to_string());
    }
    let tail = |prefix: &str| rdev_name.strip_prefix(prefix).filter(|t| !t.is_empty());
    if let Some(l) = tail("Key").filter(|t| t.len() == 1 && t.as_bytes()[0].is_ascii_uppercase()) {
        return Some(format!("Key{l}"));
    }
    if let Some(d) = tail("Num").filter(|t| t.len() == 1 && t.as_bytes()[0].is_ascii_digit()) {
        return Some(format!("Digit{d}"));
    }
    if let Some(d) = tail("Kp").filter(|t| t.len() == 1 && t.as_bytes()[0].is_ascii_digit()) {
        return Some(format!("Numpad{d}"));
    }
    if let Some(n) = tail("F").and_then(|t| t.parse::<u8>().ok()).filter(|n| (1..=24).contains(n)) {
        return Some(format!("F{n}"));
    }
    None
}

/// Código físico do Windows (scan code do gancho de teclado, mais a marca de tecla estendida) →
/// `KeyboardEvent.code`. É pela posição física, como o navegador faz, então o layout do teclado não importa.
pub fn dom_code_from_scancode(scan: u32, extended: bool) -> Option<&'static str> {
    const LETTERS_Q: [&str; 10] = ["KeyQ", "KeyW", "KeyE", "KeyR", "KeyT", "KeyY", "KeyU", "KeyI", "KeyO", "KeyP"];
    const LETTERS_A: [&str; 9] = ["KeyA", "KeyS", "KeyD", "KeyF", "KeyG", "KeyH", "KeyJ", "KeyK", "KeyL"];
    const LETTERS_Z: [&str; 7] = ["KeyZ", "KeyX", "KeyC", "KeyV", "KeyB", "KeyN", "KeyM"];
    const DIGITS: [&str; 10] =
        ["Digit1", "Digit2", "Digit3", "Digit4", "Digit5", "Digit6", "Digit7", "Digit8", "Digit9", "Digit0"];
    const F1_10: [&str; 10] = ["F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10"];
    let code = match (scan, extended) {
        (0x01, _) => "Escape",
        (0x02..=0x0B, _) => DIGITS[(scan - 0x02) as usize],
        (0x0C, _) => "Minus",
        (0x0D, _) => "Equal",
        (0x0E, _) => "Backspace",
        (0x0F, _) => "Tab",
        (0x10..=0x19, _) => LETTERS_Q[(scan - 0x10) as usize],
        (0x1A, _) => "BracketLeft",
        (0x1B, _) => "BracketRight",
        (0x1C, false) => "Enter",
        (0x1C, true) => "NumpadEnter",
        (0x1D, false) => "ControlLeft",
        (0x1D, true) => "ControlRight",
        (0x1E..=0x26, _) => LETTERS_A[(scan - 0x1E) as usize],
        (0x27, _) => "Semicolon",
        (0x28, _) => "Quote",
        (0x29, _) => "Backquote",
        (0x2A, _) => "ShiftLeft",
        (0x2B, _) => "Backslash",
        (0x2C..=0x32, _) => LETTERS_Z[(scan - 0x2C) as usize],
        (0x33, _) => "Comma",
        (0x34, _) => "Period",
        (0x35, false) => "Slash",
        (0x35, true) => "NumpadDivide",
        (0x36, _) => "ShiftRight",
        (0x37, false) => "NumpadMultiply",
        (0x37, true) => "PrintScreen",
        (0x38, false) => "AltLeft",
        (0x38, true) => "AltRight",
        (0x39, _) => "Space",
        (0x3A, _) => "CapsLock",
        (0x3B..=0x44, _) => F1_10[(scan - 0x3B) as usize],
        (0x45, false) => "Pause",
        (0x45, true) => "NumLock",
        (0x46, _) => "ScrollLock",
        (0x47, false) => "Numpad7",
        (0x47, true) => "Home",
        (0x48, false) => "Numpad8",
        (0x48, true) => "ArrowUp",
        (0x49, false) => "Numpad9",
        (0x49, true) => "PageUp",
        (0x4A, _) => "NumpadSubtract",
        (0x4B, false) => "Numpad4",
        (0x4B, true) => "ArrowLeft",
        (0x4C, _) => "Numpad5",
        (0x4D, false) => "Numpad6",
        (0x4D, true) => "ArrowRight",
        (0x4E, _) => "NumpadAdd",
        (0x4F, false) => "Numpad1",
        (0x4F, true) => "End",
        (0x50, false) => "Numpad2",
        (0x50, true) => "ArrowDown",
        (0x51, false) => "Numpad3",
        (0x51, true) => "PageDown",
        (0x52, false) => "Numpad0",
        (0x52, true) => "Insert",
        (0x53, false) => "NumpadDecimal",
        (0x53, true) => "Delete",
        (0x56, _) => "IntlBackslash",
        (0x57, _) => "F11",
        (0x58, _) => "F12",
        (0x5B, true) => "MetaLeft",
        (0x5C, true) => "MetaRight",
        (0x5D, true) => "ContextMenu",
        (0x73, _) => "IntlRo",
        (0x7E, _) => "NumpadComma",
        _ => return None,
    };
    Some(code)
}
