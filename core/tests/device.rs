//! O modo Botões: a sigla de cada golpe vira o botão do aparelho.
use sf6_core::data::content_for;
use sf6_core::games::GAMES;
use sf6_core::input::bindings::{Binding, Bindings, default_bindings_for, set_binding};
use sf6_core::input::device::{Device, any_of, presses};
use sf6_core::input::layout::Layout;
use sf6_core::input::types::Control;
use sf6_core::notation::{TokenKind, tokenize_with};

fn nomes_com(b: &Bindings, layout: Layout, simples: bool, device: Device, sigla: &str) -> Option<Vec<String>> {
    presses(layout, simples, device, b, sigla).map(|l| l.into_iter().map(|p| p.name).collect())
}

/// "X+Y", ou "-" quando a sigla fica como está.
fn nomes(layout: Layout, simples: bool, device: Device, sigla: &str) -> String {
    nomes_com(&default_bindings_for(layout), layout, simples, device, sigla).map_or("-".into(), |l| l.join("+"))
}

fn confere(layout: Layout, simples: bool, esperado: &[(&str, &str, &str, &str)]) {
    for (sigla, xbox, playstation, teclado) in esperado {
        let lidos = Device::ALL.map(|d| nomes(layout, simples, d, sigla));
        assert_eq!(lidos, [*xbox, *playstation, *teclado], "{layout:?} {sigla}");
    }
}

#[test]
fn botoes_de_fabrica_do_classico() {
    confere(
        Layout::Sf6,
        false,
        &[
            ("LP", "X", "□", "U"),
            ("MP", "Y", "△", "I"),
            ("HP", "RB", "R1", "O"),
            ("LK", "A", "✕", "J"),
            ("MK", "B", "○", "K"),
            ("HK", "RT", "R2", "L"),
            ("P", "X", "□", "U"),
            ("KK", "A+B", "✕+○", "J+K"),
            ("PPP", "X+Y+RB", "□+△+R1", "U+I+O"),
            ("DI", "LT", "L2", "Y"),
            ("DR", "-", "-", "-"),
            ("SA1", "-", "-", "-"),
        ],
    );
}

#[test]
fn botoes_de_fabrica_do_moderno() {
    confere(
        Layout::Sf6,
        true,
        &[
            ("L", "X", "□", "U"),
            ("M", "A", "✕", "J"),
            ("H", "B", "○", "K"),
            ("SP", "Y", "△", "I"),
            ("Auto", "RT", "R2", "L"),
            ("DI", "LB", "L1", "Y"),
            ("DRC", "-", "-", "-"),
        ],
    );
}

#[test]
fn botoes_de_fabrica_do_tekken_e_do_strive() {
    confere(
        Layout::Tekken,
        false,
        &[
            ("1", "X", "□", "U"),
            ("2", "Y", "△", "I"),
            ("3", "A", "✕", "J"),
            ("4", "B", "○", "K"),
            ("1+2", "X+Y", "□+△", "U+I"),
            ("2+3", "Y+A", "△+✕", "I+J"),
        ],
    );
    confere(
        Layout::Strive,
        false,
        &[
            ("P", "X", "□", "J"),
            ("K", "A", "✕", "U"),
            ("S", "Y", "△", "I"),
            ("H", "B", "○", "O"),
            ("D", "RB", "R1", "L"),
            ("RRC", "-", "-", "-"),
        ],
    );
}

#[test]
fn botoes_de_fabrica_do_nexus() {
    // no teclado o jogo não publicou as teclas: ficam as letras
    confere(
        Layout::Strive,
        true,
        &[
            ("L", "X", "□", "-"),
            ("M", "Y", "△", "-"),
            ("H", "B", "○", "-"),
            ("D", "A", "✕", "-"),
            ("SP", "RB", "R1", "-"),
            ("RRC", "-", "-", "-"),
        ],
    );
}

#[test]
fn a_calibracao_da_pessoa_vale_no_classico_e_nao_no_moderno() {
    let b = default_bindings_for(Layout::Sf6);
    let b = set_binding(&b, Control::HP, Binding::Pad { index: 4 });
    let b = set_binding(&b, Control::HP, Binding::Key { code: "Space".into() });
    let le = |simples, d, sigla| nomes_com(&b, Layout::Sf6, simples, d, sigla).map(|l| l.join("+"));
    assert_eq!(le(false, Device::Playstation, "HP").as_deref(), Some("L1"));
    assert_eq!(le(false, Device::Keyboard, "HP").as_deref(), Some("Espaço"));
    assert_eq!(le(true, Device::Xbox, "H").as_deref(), Some("B"));
}

#[test]
fn sem_botao_neste_aparelho_a_sigla_fica() {
    // o A passa do LK para o LP: o LK fica só no teclado
    let b = set_binding(&default_bindings_for(Layout::Sf6), Control::LP, Binding::Pad { index: 0 });
    assert_eq!(nomes_com(&b, Layout::Sf6, false, Device::Xbox, "LK"), None);
    assert_eq!(nomes_com(&b, Layout::Sf6, false, Device::Xbox, "KK"), None);
    assert_eq!(nomes_com(&b, Layout::Sf6, false, Device::Keyboard, "LK"), Some(vec!["J".into()]));
}

#[test]
fn atalho_calibrado_do_tekken_vira_um_botao_so() {
    let b = set_binding(&default_bindings_for(Layout::Tekken), Control::HP, Binding::Pad { index: 6 });
    assert_eq!(nomes_com(&b, Layout::Tekken, false, Device::Xbox, "1+2"), Some(vec!["LT".into()]));
    assert_eq!(nomes_com(&b, Layout::Tekken, false, Device::Keyboard, "1+2"), Some(vec!["U".into(), "I".into()]));
}

/// Todo botão escrito num combo tem o seu nos três aparelhos; o NEXUS, só nos dois controles.
#[test]
fn todo_botao_dos_combos_tem_o_seu() {
    for game in GAMES {
        let layout = Layout::of(game.id);
        let b = default_bindings_for(layout);
        for x in content_for(game.id).all_combos() {
            let modern = x.combo.modern_input.as_deref();
            let versoes =
                [Some((x.combo.input.as_str(), game.notation, false)), modern.map(|m| (m, game.modern_notation, true))];
            for (input, notation, simples) in versoes.into_iter().flatten() {
                for t in tokenize_with(input, notation).iter().filter(|t| t.kind == TokenKind::Button) {
                    let nexus = simples && layout == Layout::Strive;
                    for d in Device::ALL.into_iter().filter(|d| !nexus || *d != Device::Keyboard) {
                        let achou = presses(layout, simples, d, &b, &t.value);
                        assert!(achou.is_some(), "{}: {} ({d:?})", x.combo.id, t.value);
                    }
                }
            }
        }
    }
}

/// O que a tela Controles diz do Moderno é o que o modo Botões mostra.
#[test]
fn o_moderno_do_teclado_e_o_da_tela_controles() {
    let texto = include_str!("../data/sf6/devices.json");
    for (sigla, nome) in [
        ("L", "leve"),
        ("M", "médio"),
        ("H", "pesado"),
        ("SP", "especial"),
        ("Auto", "assistência"),
        ("DI", "Drive Impact"),
    ] {
        let tecla = nomes(Layout::Sf6, true, Device::Keyboard, sigla);
        assert!(texto.contains(&format!("{tecla} {nome}")), "{tecla} {nome}");
    }
}

#[test]
fn siglas_que_pedem_mais_de_um_botao_dizem_o_que_pedem() {
    assert_eq!(any_of(Layout::Sf6, "P"), Some("qualquer soco"));
    assert_eq!(any_of(Layout::Strive, "P"), None);
    assert_eq!(any_of(Layout::Sf6, "HP"), None);
}
