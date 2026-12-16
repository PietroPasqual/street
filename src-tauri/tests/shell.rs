use gilrs::{Axis, Button};
use sf6_guia_lib::keyboard::Filter;
use sf6_guia_lib::pads::{axis_index, button_index};
use sf6_guia_lib::window::{Bounds, CompactState};

fn codes(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn filtro_ignora_tecla_fora_da_lista() {
    let mut f = Filter::default();
    f.set_allowed(&codes(&["KeyU"]));
    assert!(!f.accept("KeyZ", true));
    assert!(f.accept("KeyU", true));
}

#[test]
fn filtro_ignora_repeticao_e_soltar_sem_apertar() {
    let mut f = Filter::default();
    f.set_allowed(&codes(&["KeyU"]));
    assert!(!f.accept("KeyU", false));
    assert!(f.accept("KeyU", true));
    assert!(!f.accept("KeyU", true));
    assert!(f.accept("KeyU", false));
    assert!(!f.accept("KeyU", false));
}

#[test]
fn filtro_vazio_depois_de_parar() {
    let mut f = Filter::default();
    f.set_allowed(&codes(&["KeyU"]));
    assert!(f.accept("KeyU", true));
    f.clear();
    assert!(!f.accept("KeyU", false));
    assert!(!f.accept("KeyU", true));
}

#[test]
fn botoes_no_mapeamento_padrao() {
    let expected = [
        (Button::South, 0),
        (Button::East, 1),
        (Button::West, 2),
        (Button::North, 3),
        (Button::LeftTrigger, 4),
        (Button::RightTrigger, 5),
        (Button::LeftTrigger2, 6),
        (Button::RightTrigger2, 7),
        (Button::Select, 8),
        (Button::Start, 9),
        (Button::LeftThumb, 10),
        (Button::RightThumb, 11),
        (Button::DPadUp, 12),
        (Button::DPadDown, 13),
        (Button::DPadLeft, 14),
        (Button::DPadRight, 15),
    ];
    for (b, i) in expected {
        assert_eq!(button_index(b), Some(i), "{b:?}");
    }
    assert_eq!(button_index(Button::Unknown), None);
}

#[test]
fn eixo_y_invertido() {
    assert_eq!(axis_index(Axis::LeftStickX), Some((0, 1.0)));
    assert_eq!(axis_index(Axis::LeftStickY), Some((1, -1.0)));
    assert_eq!(axis_index(Axis::RightStickX), Some((2, 1.0)));
    assert_eq!(axis_index(Axis::RightStickY), Some((3, -1.0)));
    assert_eq!(axis_index(Axis::Unknown), None);
}

const NORMAL: Bounds = Bounds { x: 10, y: 20, width: 1280, height: 800, maximized: false };

#[test]
fn compacta_guarda_e_restaura_o_tamanho() {
    let mut s = CompactState::default();
    s.enter(NORMAL);
    assert_eq!(s.leave(), Some(NORMAL));
    assert_eq!(s.leave(), None);
}

#[test]
fn entrar_duas_vezes_nao_perde_o_tamanho_original() {
    let mut s = CompactState::default();
    s.enter(NORMAL);
    s.enter(Bounds { x: 0, y: 0, width: 620, height: 340, maximized: false });
    assert_eq!(s.leave(), Some(NORMAL));
}
