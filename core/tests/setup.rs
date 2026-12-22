use sf6_core::data::{Character, Combo, Situation, characters};
use sf6_core::input::combo::parse_combo_for;
use sf6_core::setup::{Setting, Setup, training_setup};

fn all() -> impl Iterator<Item = (&'static Character, &'static Combo, Setup)> {
    characters().iter().flat_map(|c| {
        c.combos.iter().map(move |combo| (c, combo, training_setup(combo, &parse_combo_for(c, &combo.input))))
    })
}

fn how<'a>(list: &'a [Setting], option: &str) -> &'a str {
    list.iter().find(|s| s.option == option).map_or("", |s| s.how.as_str())
}

#[test]
fn todo_combo_do_sf6_tem_uma_montagem_para_aprender_e_outra_para_valer() {
    for (_, combo, s) in all() {
        assert!(s.learn.len() >= 3 && !s.real.is_empty() && !s.goal.is_empty(), "{}", combo.id);
        for list in [&s.learn, &s.real] {
            for (i, x) in list.iter().enumerate() {
                assert!(x.how.ends_with('.') && !x.how.contains(".."), "{}: {}", combo.id, x.how);
                assert!(list[..i].iter().all(|y| y.option != x.option), "{}: {} repetido", combo.id, x.option);
            }
        }
    }
}

#[test]
fn o_counter_pedido_e_o_do_golpe_que_abre_o_combo() {
    for (_, combo, s) in all() {
        let counter = how(&s.learn, "Counter");
        if combo.input.starts_with("PC ") {
            assert!(counter.starts_with("Sempre Punish Counter"), "{}", combo.id);
        } else if combo.input.starts_with("CH ") {
            assert!(counter.starts_with("Sempre Counter Hit"), "{}", combo.id);
        } else if combo.situation == Some(Situation::Confirmacao) {
            assert!(counter.starts_with("Normal"), "{}", combo.id);
        }
    }
}

#[test]
fn canto_reinicia_no_canto_e_confirmacao_usa_guarda_aleatoria() {
    for (_, combo, s) in all() {
        let corner = how(&s.learn, "Posição ao reiniciar").contains("canto");
        assert_eq!(corner, combo.situation == Some(Situation::Canto), "{}", combo.id);
        if combo.situation == Some(Situation::Confirmacao) {
            assert!(how(&s.real, "Guarda").starts_with("Aleatória") && s.caveat.is_some(), "{}", combo.id);
        }
    }
}

#[test]
fn as_barras_dizem_so_o_que_o_combo_gasta() {
    let ryu = characters().iter().find(|c| c.id == "ryu").unwrap();
    let bars = |input: &str| {
        let s = training_setup(&ryu.combos[0], &parse_combo_for(ryu, input));
        how(&s.learn, "Barras").to_owned()
    };
    assert_eq!(bars("2MK > 236HP"), "");
    assert_eq!(
        bars("2MK > SA3"),
        "Super sempre cheia (\"SA Gauge Recovery\" em \"Always Fixed\"), para repetir sem esperar encher."
    );
    assert_eq!(
        bars("5HP > DRC 5HP > 236PP"),
        "Drive sempre cheia (\"Drive Gauge Recovery\" em \"Always Fixed\"). Drive Rush cancelando um golpe gasta 3 barras; especial OD gasta 2 barras."
    );
    assert_eq!(
        bars("DR 5HP > 236236P"),
        "Drive e Super sempre cheias (\"Gauge Recovery\" em \"Always Fixed\"). Drive Rush saindo do Parry gasta 1 barra."
    );
}
