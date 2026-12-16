use sf6_core::keymap::{dom_code, dom_code_from_scancode};

#[test]
fn traduz_nomes_do_rdev_para_os_nomes_do_navegador() {
    assert_eq!(dom_code("KeyA").as_deref(), Some("KeyA"));
    assert_eq!(dom_code("Space").as_deref(), Some("Space"));
    assert_eq!(dom_code("Num1").as_deref(), Some("Digit1"));
    assert_eq!(dom_code("SemiColon").as_deref(), Some("Semicolon"));
    assert_eq!(dom_code("ControlLeft").as_deref(), Some("ControlLeft"));
    assert_eq!(dom_code("Alt").as_deref(), Some("AltLeft"));
    assert_eq!(dom_code("AltGr").as_deref(), Some("AltRight"));
    assert_eq!(dom_code("F2").as_deref(), Some("F2"));
    assert_eq!(dom_code("Kp1").as_deref(), Some("Numpad1"));
    assert_eq!(dom_code("Return").as_deref(), Some("Enter"));
    assert_eq!(dom_code("UpArrow").as_deref(), Some("ArrowUp"));
}

#[test]
fn nome_desconhecido_da_none() {
    assert_eq!(dom_code("Unknown(999)"), None);
    assert_eq!(dom_code(""), None);
}

#[test]
fn no_windows_traduz_pela_posicao_fisica() {
    assert_eq!(dom_code_from_scancode(0x1E, false), Some("KeyA"));
    assert_eq!(dom_code_from_scancode(0x16, false), Some("KeyU"));
    assert_eq!(dom_code_from_scancode(0x39, false), Some("Space"));
    assert_eq!(dom_code_from_scancode(0x02, false), Some("Digit1"));
    assert_eq!(dom_code_from_scancode(0x27, false), Some("Semicolon"));
    assert_eq!(dom_code_from_scancode(0x1D, false), Some("ControlLeft"));
    assert_eq!(dom_code_from_scancode(0x1D, true), Some("ControlRight"));
    assert_eq!(dom_code_from_scancode(0x3C, false), Some("F2"));
    assert_eq!(dom_code_from_scancode(0x3E, false), Some("F4"));
    assert_eq!(dom_code_from_scancode(0x73, false), Some("IntlRo"));
}

#[test]
fn com_numlock_desligado_o_teclado_numerico_mantem_o_nome() {
    // sem a marca de tecla estendida é o teclado numérico, com NumLock ligado ou não
    assert_eq!(dom_code_from_scancode(0x4F, false), Some("Numpad1"));
    assert_eq!(dom_code_from_scancode(0x50, false), Some("Numpad2"));
    assert_eq!(dom_code_from_scancode(0x48, false), Some("Numpad8"));
    assert_eq!(dom_code_from_scancode(0x52, false), Some("Numpad0"));
    assert_eq!(dom_code_from_scancode(0x53, false), Some("NumpadDecimal"));
    // com a marca, são as setas e o bloco de edição
    assert_eq!(dom_code_from_scancode(0x48, true), Some("ArrowUp"));
    assert_eq!(dom_code_from_scancode(0x4F, true), Some("End"));
    assert_eq!(dom_code_from_scancode(0x1C, true), Some("NumpadEnter"));
}

#[test]
fn codigo_desconhecido_da_none() {
    assert_eq!(dom_code_from_scancode(0x7FF, false), None);
}
