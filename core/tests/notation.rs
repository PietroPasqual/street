use sf6_core::notation::{
    GGST, SF6, SF6_MODERN, TEKKEN, Token, TokenKind, to_arrows, to_arrows_with, tokenize, tokenize_with,
};

fn dir(v: &str, a: &str) -> Token {
    Token { kind: TokenKind::Dir, value: v.into(), arrow: a.into() }
}
fn button(v: &str) -> Token {
    Token { kind: TokenKind::Button, value: v.into(), arrow: String::new() }
}
fn sep(v: &str) -> Token {
    Token { kind: TokenKind::Sep, value: v.into(), arrow: String::new() }
}
fn text(v: &str) -> Token {
    Token { kind: TokenKind::Text, value: v.into(), arrow: String::new() }
}

#[test]
fn separa_direcao_e_botao_de_um_especial() {
    assert_eq!(tokenize("236HP"), vec![dir("236", "↓↘→"), button("HP")]);
}

#[test]
fn reconhece_separadores_de_combo() {
    assert_eq!(tokenize("2MK > 236LP"), vec![dir("2", "↓"), button("MK"), sep(">"), dir("236", "↓↘→"), button("LP")]);
}

#[test]
fn trata_mecanicas_do_jogo_como_texto() {
    assert_eq!(tokenize("DR"), vec![text("DR")]);
    assert_eq!(tokenize("SA1"), vec![text("SA1")]);
    assert_eq!(tokenize("DRC"), vec![text("DRC")]);
}

#[test]
fn entende_direcao_segurada() {
    assert_eq!(tokenize("[4]6P"), vec![dir("[4]6", "[←]→"), button("P")]);
}

#[test]
fn retorna_lista_vazia_para_entrada_vazia() {
    assert!(tokenize("").is_empty());
    assert!(tokenize("   ").is_empty());
}

#[test]
fn nunca_quebra_com_entradas_estranhas() {
    for s in ["xx", "~", "j.", "???", "2", "P", "((", "5", "DR~DR", "[", "[4", "ç", "Ã0"] {
        let _ = tokenize(s);
    }
}

#[test]
fn converte_numpad_em_setas() {
    assert_eq!(to_arrows("623P"), "→↓↘ P");
}

#[test]
fn omite_o_neutro_5() {
    assert_eq!(to_arrows("5LP"), "LP");
}

#[test]
fn mantem_prefixo_de_pulo_como_texto() {
    assert_eq!(to_arrows("j.HK"), "j.HK");
}

#[test]
fn converte_um_combo_inteiro() {
    assert_eq!(to_arrows("2MK > 236LP"), "↓ MK > ↓↘→ LP");
}

#[test]
fn reconhece_360_e_720_como_giro() {
    assert_eq!(tokenize("360P"), vec![dir("360", "360°"), button("P")]);
    assert_eq!(to_arrows("720P"), "720° P");
}

#[test]
fn reconhece_ppp_e_kkk_como_um_so_aperto() {
    assert_eq!(tokenize("6KKK"), vec![dir("6", "→"), button("KKK")]);
    assert_eq!(tokenize("PPP"), vec![button("PPP")]);
}

#[test]
fn palavras_com_acento_viram_um_texto_so() {
    assert_eq!(tokenize("Ação"), vec![text("Ação")]);
}

#[test]
fn notacao_do_strive() {
    assert_eq!(
        tokenize_with("c.S > 2H > 236S RC 66", &GGST),
        vec![
            text("c."),
            button("S"),
            sep(">"),
            dir("2", "↓"),
            button("H"),
            sep(">"),
            dir("236", "↓↘→"),
            button("S"),
            text("RC"),
            dir("66", "→→"),
        ]
    );
    assert_eq!(to_arrows_with("j.D", &GGST), "j.D");
    assert_eq!(tokenize_with("632146H", &GGST).last(), Some(&button("H")));
    assert_eq!(tokenize_with("2K > 2D", &GGST)[4], button("D"));
}

#[test]
fn notacao_do_sf6_nao_muda() {
    for input in ["2MK xx 236HP", "5LP > DR 5MP", "j.HK, 2HP xx SA3"] {
        assert_eq!(tokenize(input), tokenize_with(input, &SF6), "{input}");
    }
}

#[test]
fn tekken_direcao_em_letras_e_botao_em_numero() {
    assert_eq!(tokenize_with("df+1", &TEKKEN), vec![dir("df", "↘"), button("1")]);
    assert_eq!(tokenize_with("d/f+1", &TEKKEN), vec![dir("d/f", "↘"), button("1")]);
    assert_eq!(tokenize_with("d+3+4", &TEKKEN), vec![dir("d", "↓"), button("3+4")]);
    assert_eq!(tokenize_with("1+2", &TEKKEN), vec![button("1+2")]);
}

#[test]
fn tekken_cadeias_e_movimentos() {
    assert_eq!(tokenize_with("1,2", &TEKKEN), vec![button("1"), sep(","), button("2")]);
    assert_eq!(
        tokenize_with("f,F+2", &TEKKEN),
        vec![dir("f", "→"), sep(","), dir("F", "→"), button("2")],
        "F maiúsculo é segurar para frente"
    );
    assert_eq!(
        tokenize_with("f,n,d,df+2", &TEKKEN),
        vec![dir("f", "→"), sep(","), dir("n", "N"), sep(","), dir("d", "↓"), sep(","), dir("df", "↘"), button("2")]
    );
    assert_eq!(
        tokenize_with("df+1:4", &TEKKEN),
        vec![dir("df", "↘"), button("1"), sep(":"), button("4")],
        "dois-pontos é o just frame"
    );
}

#[test]
fn tekken_mecanicas_e_posturas_viram_texto() {
    assert_eq!(tokenize_with("ws2", &TEKKEN), vec![text("ws"), button("2")]);
    assert_eq!(tokenize_with("CH f+4", &TEKKEN), vec![text("CH"), dir("f", "→"), button("4")]);
    assert_eq!(tokenize_with("ZEN.u+1 T!", &TEKKEN), vec![text("ZEN."), dir("u", "↑"), button("1"), text("T!")]);
    // "dash" não é d + "ash"
    assert_eq!(tokenize_with("dash b+3", &TEKKEN), vec![text("dash"), dir("b", "←"), button("3")]);
    // postura com nome de mecânica e mecânica dentro de um nome maior
    assert_eq!(tokenize_with("FC.df+1", &TEKKEN), vec![text("FC."), dir("df", "↘"), button("1")]);
    assert_eq!(tokenize_with("WRA.1", &TEKKEN), vec![text("WRA."), button("1")]);
    assert_eq!(tokenize_with("qcf+1", &TEKKEN), vec![text("qcf"), button("1")]);
}

#[test]
fn tekken_combo_inteiro_em_setas() {
    assert_eq!(to_arrows_with("d/f+1 > b+3~F > ZEN.1,3 T!", &TEKKEN), "↘ 1 > ← 3 ~ → > ZEN.1 , 3 T!");
}

#[test]
fn numeros_no_tekken_sao_botoes_e_no_sf6_continuam_direcoes() {
    assert_eq!(tokenize_with("2", &TEKKEN), vec![button("2")]);
    assert_eq!(tokenize("2"), vec![dir("2", "↓")]);
}

mod desenhos {
    use sf6_core::notation::{Motion, MotionPart, motion_name, motions, word_motion};

    fn arc(from: u16, to: u16, clockwise: bool, d: &str) -> MotionPart {
        MotionPart { motion: Motion::Arc { from, to, clockwise }, digits: d.into() }
    }
    fn setas(a: &str, d: &str) -> MotionPart {
        MotionPart { motion: Motion::Arrows(a.into()), digits: d.into() }
    }

    #[test]
    fn meia_lua_vira_um_desenho_so() {
        assert_eq!(motions("236"), vec![arc(90, 0, false, "236")]);
        assert_eq!(motions("214"), vec![arc(90, 180, true, "214")]);
        assert_eq!(motion_name("236"), Some("Meia-lua para frente"));
    }

    #[test]
    fn meia_volta_e_shoryuken() {
        assert_eq!(motions("41236"), vec![arc(180, 0, false, "41236")]);
        assert_eq!(motions("63214"), vec![arc(0, 180, true, "63214")]);
        assert_eq!(motions("623"), vec![MotionPart { motion: Motion::Dragon { back: false }, digits: "623".into() }]);
        assert_eq!(motions("421"), vec![MotionPart { motion: Motion::Dragon { back: true }, digits: "421".into() }]);
    }

    #[test]
    fn super_de_duas_meias_luas_e_meia_volta_com_seta() {
        assert_eq!(motions("236236"), vec![arc(90, 0, false, "236"), arc(90, 0, false, "236")]);
        assert_eq!(motions("632146"), vec![arc(0, 180, true, "63214"), setas("→", "6")]);
    }

    #[test]
    fn direcoes_soltas_e_carga_continuam_em_setas() {
        assert_eq!(motions("2"), vec![setas("↓", "2")]);
        assert_eq!(motions("22"), vec![setas("↓↓", "22")]);
        assert_eq!(motions("66"), vec![setas("→→", "66")]);
        assert_eq!(motions("[4]6"), vec![setas("[←]→", "[4]6")]);
        assert_eq!(motions("23"), vec![setas("↓↘", "23")]);
    }

    #[test]
    fn giro_e_meia_lua_por_extenso() {
        assert_eq!(motions("360"), vec![MotionPart { motion: Motion::Spin { turns: 1 }, digits: "360".into() }]);
        assert_eq!(motions("720"), vec![MotionPart { motion: Motion::Spin { turns: 2 }, digits: "720".into() }]);
        assert_eq!(word_motion("qcf"), Some(arc(90, 0, false, "qcf")));
        assert_eq!(word_motion("hcb"), Some(arc(0, 180, true, "hcb")));
        assert_eq!(word_motion("ws"), None);
    }

    #[test]
    fn nunca_quebra() {
        for s in ["", "5", "[", "[4", "55", "9999", "12369874", "]"] {
            let _ = motions(s);
        }
    }
}

mod ligacoes {
    use std::collections::HashSet;

    use sf6_core::data::content_for;
    use sf6_core::games::GAMES;
    use sf6_core::notation::{GGST, Link, SF6, TEKKEN, TokenKind, WordTone, tokenize_with};

    #[test]
    fn o_mesmo_sinal_tem_o_sentido_de_cada_jogo() {
        assert_eq!([">", "xx", ",", "~"].map(|s| SF6.link(s)), [Link::Cancel, Link::Cancel, Link::Link, Link::Chain]);
        assert_eq!([">", ",", "~"].map(|s| GGST.link(s)), [Link::Cancel, Link::Link, Link::Chain]);
        assert_eq!([">", ",", "~", ":"].map(|s| TEKKEN.link(s)), [Link::Next, Link::Same, Link::Chain, Link::Exact]);
    }

    #[test]
    fn cada_ligacao_tem_desenho_leitura_e_explicacao_proprios() {
        for of in [Link::id, Link::label, Link::meaning] {
            let texts: HashSet<_> = Link::ALL.iter().map(|l| of(*l)).collect();
            assert_eq!(texts.len(), Link::ALL.len());
            assert!(texts.iter().all(|t| !t.is_empty()));
        }
    }

    #[test]
    fn mecanicas_tem_tom_proprio() {
        for w in ["DR", "DRC", "DI"] {
            assert_eq!(SF6.word_tone(w), WordTone::Drive, "{w}");
        }
        for w in ["SA1", "SA2", "SA3", "CA"] {
            assert_eq!(SF6.word_tone(w), WordTone::Super, "{w}");
        }
        assert_eq!((SF6.word_tone("PC"), SF6.word_tone("CH")), (WordTone::Counter, WordTone::Counter));
        assert_eq!((SF6.word_tone("dl."), SF6.word_tone("j.")), (WordTone::Delay, WordTone::Plain));
        assert_eq!((GGST.word_tone("RRC"), GGST.word_tone("CL")), (WordTone::Drive, WordTone::Counter));
        assert_eq!((TEKKEN.word_tone("T!"), TEKKEN.word_tone("W!")), (WordTone::Drive, WordTone::Drive));
        assert_eq!((TEKKEN.word_tone("HB!"), TEKKEN.word_tone("H.")), (WordTone::Super, WordTone::Super));
        assert_eq!((TEKKEN.word_tone("ZEN."), TEKKEN.word_tone("dash")), (WordTone::Plain, WordTone::Plain));
    }

    #[test]
    fn toda_mecanica_colorida_dos_combos_tem_explicacao() {
        for g in &GAMES {
            let content = content_for(g.id);
            for c in content.all_combos() {
                for t in tokenize_with(&c.combo.input, g.notation) {
                    if t.kind == TokenKind::Text && g.notation.word_tone(&t.value) != WordTone::Plain {
                        assert!(content.explain(&t.value).is_some(), "{} sem explicação em {}", t.value, g.id);
                    }
                }
            }
        }
    }
}

#[test]
fn super_pulo_no_moderno_nao_vira_o_botao_h() {
    assert_eq!(tokenize_with("HJC~j.H", &SF6_MODERN), [text("HJC"), sep("~"), text("j."), button("H")]);
}
