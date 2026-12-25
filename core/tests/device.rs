//! O modo Botões: a sigla de cada golpe vira o botão do aparelho.
use sf6_core::data::content_for;
use sf6_core::games::GAMES;
use sf6_core::input::bindings::{Binding, Bindings, default_bindings_for, set_binding};
use sf6_core::input::combo::super_input;
use sf6_core::input::device::{Device, any_of, motion_after, presses};
use sf6_core::input::layout::Layout;
use sf6_core::input::types::Control;
use sf6_core::notation::{SF6, TokenKind, WordTone, tokenize_with};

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
            ("DI", "LB", "L1", "Y"),
            ("DP", "LT", "L2", "H"),
            ("DR", "LT", "L2", "H"),
            ("DRC", "LT", "L2", "H"),
            // só direção
            ("dash", "", "", ""),
            ("PC", "-", "-", "-"),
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
            ("DP", "RB", "R1", "O"),
            ("DR", "RB", "R1", "O"),
            ("DRC", "RB", "R1", "O"),
            ("dash", "", "", ""),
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
            ("RRC", "X+A+Y", "□+✕+△", "J+U+I"),
            ("PRC", "X+A+Y", "□+✕+△", "J+U+I"),
            ("dash", "LS", "L3", "Q"),
            ("microdash", "LS", "L3", "Q"),
            ("dc", "LS", "L3", "Q"),
            // o pulo é uma direção à escolha
            ("jc", "-", "-", "-"),
        ],
    );
}

#[test]
fn botoes_de_fabrica_do_granblue() {
    confere(
        Layout::Granblue,
        false,
        &[
            ("L", "X", "□", "U"),
            ("M", "Y", "△", "I"),
            ("H", "B", "○", "K"),
            ("U", "A", "✕", "J"),
            ("S", "RB", "R1", "P"),
            ("T", "LB", "L1", "O"),
            ("RS", "Y+B", "△+○", "I+K"),
            ("RC", "Y+B", "△+○", "I+K"),
            ("microdash", "LT", "L2", "L"),
        ],
    );
}

#[test]
fn botoes_de_fabrica_do_2xko() {
    confere(
        Layout::Xko,
        false,
        &[
            ("L", "X", "□", "J"),
            ("M", "Y", "△", "K"),
            ("H", "B", "○", "L"),
            ("S1", "LB", "L1", "M"),
            ("S2", "RB", "R1", ","),
            ("T", "A", "✕", "."),
            ("dash", "RT", "R2", "Espaço"),
            ("Super1", "LB+X", "L1+□", "M+J"),
            ("Ultimate", "LB+RB", "L1+R1", "M+,"),
            ("Throw", "Y+B", "△+○", "K+L"),
        ],
    );
}

#[test]
fn botoes_de_fabrica_do_bbcf() {
    confere(
        Layout::Blazblue,
        false,
        &[
            ("A", "X", "□", "J"),
            ("B", "Y", "△", "K"),
            ("C", "B", "○", "L"),
            ("D", "A", "✕", "U"),
            ("CT", "X+Y", "□+△", "J+K"),
            ("RC", "X+Y+B", "□+△+○", "J+K+L"),
            ("OD", "X+Y+B+A", "□+△+○+✕", "J+K+L+U"),
            ("Throw", "Y+B", "△+○", "K+L"),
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
            ("RRC", "X+Y", "□+△", "-"),
            ("dash", "LB", "L1", "-"),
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
fn siglas_que_pedem_mais_de_um_botao_dizem_o_que_pedem() {
    assert_eq!(any_of(Layout::Sf6, "P"), Some("qualquer soco"));
    assert_eq!(any_of(Layout::Strive, "P"), None);
    assert_eq!(any_of(Layout::Sf6, "HP"), None);
}

/// As teclas e os botões de fábrica que a tela Controles mostra são os que o app lê e os que o modo Botões escreve.
#[test]
fn a_tela_controles_mostra_as_teclas_e_os_botoes_do_app() {
    type Linhas = &'static [(&'static str, &'static str)];
    let tabela: [(&str, bool, Option<&str>, Linhas); 7] = [
        (
            "sf6",
            false,
            None,
            &[
                ("LP", "LP"),
                ("MP", "MP"),
                ("HP", "HP"),
                ("LK", "LK"),
                ("MK", "MK"),
                ("HK", "HK"),
                ("DP", "Drive Parry"),
                ("DI", "Drive Impact"),
            ],
        ),
        (
            "sf6",
            true,
            Some("Moderno"),
            &[
                ("L", "L"),
                ("M", "M"),
                ("H", "H"),
                ("SP", "SP"),
                ("Auto", "Auto"),
                ("DP", "Drive Parry"),
                ("DI", "Drive Impact"),
            ],
        ),
        ("ggst", false, None, &[("P", "P"), ("K", "K"), ("S", "S"), ("H", "H"), ("D", "D"), ("dash", "Dash")]),
        (
            "ggst",
            true,
            Some("NEXUS"),
            &[("L", "L"), ("M", "M"), ("H", "H"), ("SP", "SP"), ("D", "D"), ("dash", "Dash"), ("RC", "Roman Cancel")],
        ),
        (
            "tekken8",
            false,
            None,
            &[
                ("1", "1"),
                ("2", "2"),
                ("3", "3"),
                ("4", "4"),
                ("HB!", "Heat"),
                ("1+3", "Agarrão (1+3)"),
                ("2+4", "Agarrão (2+4)"),
            ],
        ),
        (
            "gbvsr",
            false,
            None,
            &[("L", "L"), ("M", "M"), ("H", "H"), ("U", "U"), ("S", "Skill"), ("T", "Agarrão"), ("dash", "Dash")],
        ),
        (
            "2xko",
            false,
            None,
            &[("L", "L"), ("M", "M"), ("H", "H"), ("S1", "S1"), ("S2", "S2"), ("T", "T"), ("dash", "Dash")],
        ),
    ];
    for (jogo, simples, lista, acoes) in tabela {
        for (guia, aparelhos) in
            [("teclado", &[Device::Keyboard][..]), ("controle", &[Device::Xbox, Device::Playstation][..])]
        {
            let tela = content_for(jogo).devices().iter().find(|d| d.id == guia).unwrap();
            let teclas = match lista {
                None => &tela.layout,
                Some(nome) => match tela.more.iter().find(|g| g.title.contains(nome)) {
                    Some(grupo) => &grupo.layout,
                    // o NEXUS não tem teclas publicadas
                    None => continue,
                },
            };
            // `U · I · O` faz `LP · MP · HP`: a tecla certa é a da mesma posição
            let pares: Vec<(String, &str)> = teclas
                .iter()
                .flat_map(|l| {
                    let acao = l.action.split(" (").next().unwrap();
                    let (t, a): (Vec<_>, Vec<_>) = (l.key.split(" · ").collect(), acao.split(" · ").collect());
                    if t.len() == a.len() {
                        t.into_iter().map(str::to_owned).zip(a).collect()
                    } else {
                        vec![(l.key.clone(), l.action.as_str())]
                    }
                })
                .collect();
            for (sigla, acao) in acoes {
                let nomes: Vec<String> =
                    aparelhos.iter().map(|d| nomes(Layout::of(jogo), simples, *d, sigla).replace('+', " + ")).collect();
                let esperado = nomes.join(" / ");
                let achou = pares.iter().any(|(tecla, a)| *tecla == esperado && acao.starts_with(a))
                    || teclas.iter().any(|l| l.key == esperado && l.action.starts_with(acao));
                assert!(achou, "{jogo} {guia} {lista:?}: {sigla} deveria estar em {esperado}");
            }
        }
    }
}

#[test]
fn o_drive_rush_e_o_parry_e_duas_vezes_frente() {
    assert_eq!(motion_after(Layout::Sf6, "DR"), Some("66"));
    assert_eq!(motion_after(Layout::Sf6, "dash"), Some("66"));
    assert_eq!(motion_after(Layout::Sf6, "DRC"), None);
    assert_eq!(motion_after(Layout::Strive, "dash"), None);
}

#[test]
fn roman_cancel_calibrado_vira_um_botao_so() {
    let b = set_binding(&default_bindings_for(Layout::Strive), Control::Parry, Binding::Pad { index: 4 });
    assert_eq!(nomes_com(&b, Layout::Strive, false, Device::Xbox, "RRC"), Some(vec!["LB".into()]));
}

/// Todo Super escrito pelo nome num combo tem o comando na ficha do lutador.
#[test]
fn todo_super_pelo_nome_tem_comando() {
    let ryu = content_for("sf6").get_character("ryu").unwrap();
    assert_eq!(super_input(ryu, "SA3").as_deref(), Some("236236K"));
    assert_eq!(super_input(ryu, "CA").as_deref(), Some("236236K"));
    for x in content_for("sf6").all_combos() {
        let dono = content_for("sf6").get_character(&x.character_id).unwrap();
        for t in tokenize_with(&x.combo.input, &SF6).iter().filter(|t| SF6.word_tone(&t.value) == WordTone::Super) {
            assert!(super_input(dono, &t.value).is_some(), "{}: {}", x.combo.id, t.value);
        }
    }
}

/// O que sobra em palavras nos combos do SF6 e do Strive é estado, condição ou pulo: nenhuma ação de botão.
#[test]
fn nenhuma_acao_de_botao_sobra_em_palavras() {
    const SEM_BOTAO: [&str; 21] = [
        "PC", "CH", "CL", "AA", "WS", "HJC", "hjc", "jc", "j.", "c.", "f.", "dl.", "+", "[", "]", "SA1", "SA2", "SA3",
        "CA", "(", ")",
    ];
    for id in ["sf6", "ggst"] {
        let game = GAMES.iter().find(|g| g.id == id).unwrap();
        let layout = Layout::of(id);
        let b = default_bindings_for(layout);
        for x in content_for(id).all_combos() {
            let versoes = [
                Some((x.combo.input.as_str(), game.notation, false)),
                x.combo.modern_input.as_deref().map(|m| (m, game.modern_notation, true)),
            ];
            for (input, notation, simples) in versoes.into_iter().flatten() {
                for t in tokenize_with(input, notation).iter().filter(|t| t.kind == TokenKind::Text) {
                    let botao = presses(layout, simples, Device::Xbox, &b, &t.value).is_some();
                    assert!(botao || SEM_BOTAO.contains(&t.value.as_str()), "{}: {}", x.combo.id, t.value);
                }
            }
        }
    }
}

#[test]
fn o_heat_burst_do_tekken_e_o_botao_do_heat() {
    assert_eq!(nomes(Layout::Tekken, false, Device::Xbox, "HB!"), "RB");
    assert_eq!(nomes(Layout::Tekken, false, Device::Keyboard, "HB!"), "P");
}
