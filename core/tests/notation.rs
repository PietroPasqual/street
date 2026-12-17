use sf6_core::notation::{GGST, SF6, TEKKEN, Token, TokenKind, to_arrows, to_arrows_with, tokenize, tokenize_with};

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
