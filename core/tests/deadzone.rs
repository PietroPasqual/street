use sf6_core::input::deadzone::{
    DEADZONE_DEFAULT, Drift, DriftTest, apply_deadzone, clamp_deadzone, load_deadzone, save_deadzone,
};

#[test]
fn guarda_em_passos_de_cinco_por_cento_dentro_dos_limites() {
    assert_eq!(load_deadzone(None), DEADZONE_DEFAULT);
    assert_eq!(load_deadzone(Some("0.3")), DEADZONE_DEFAULT);
    assert_eq!(load_deadzone(Some(&save_deadzone(0.35))), 0.35);
    for (v, out) in [(0.0, 0.05), (0.17, 0.15), (0.18, 0.2), (5.0, 0.8), (f64::NAN, DEADZONE_DEFAULT)] {
        assert_eq!(clamp_deadzone(v), out, "{v}");
    }
}

#[test]
fn a_zona_morta_olha_a_alavanca_inteira() {
    let after = |mut axes: Vec<f64>, zone| {
        apply_deadzone(&mut axes, zone);
        axes
    };
    assert_eq!(after(vec![0.1, -0.1, 0.0, 0.2], 0.15), [0.0, 0.0, 0.0, 0.2]);
    // a diagonal cheia passa numa zona morta grande, como as retas
    assert_eq!(after(vec![0.71, 0.71], 0.8), [0.71, 0.71]);
    // o direcional que chega como eixo 9 não é alavanca
    assert_eq!(after(vec![0.0, 0.0, 0.0, 0.0, 0.1], 0.5)[4], 0.1);
    assert_eq!(after(vec![0.1], 0.5), [0.0]);
    assert!(after(vec![], 0.5).is_empty());
}

fn test(samples: &[[f64; 4]]) -> Drift {
    let mut t = DriftTest::default();
    samples.iter().for_each(|s| t.add(s));
    t.result()
}

#[test]
fn mede_o_drift_e_oferece_uma_zona_que_cobre() {
    assert_eq!(DriftTest::default().result(), Drift::Silent);
    let calm = test(&[[0.01, 0.0, 0.0, 0.02], [0.03, 0.0, 0.0, 0.0]]);
    assert!(calm.words(0.15).starts_with("Sem drift"), "{}", calm.words(0.15));
    assert_eq!(calm.offer(0.05), None);

    let covered = test(&[[0.12, 0.0, 0.0, 0.0]]);
    assert!(covered.words(0.15).contains("coberto"));
    assert_eq!(covered.offer(0.15), None);

    let drifting = test(&[[0.0, 0.0, -0.22, 0.0], [0.0, 0.0, -0.24, 0.0]]);
    assert_eq!(drifting.offer(0.15), Some(0.3));
    assert!(drifting.words(0.15).contains("24%") && drifting.words(0.15).contains("30%"));

    // quem mexeu na alavanca não tem drift
    assert_eq!(test(&[[0.0; 4], [0.9, 0.0, 0.0, 0.0]]), Drift::Touched);
    // presa quase no fim: nenhuma zona morta resolve
    let stuck = test(&[[0.95, 0.0, 0.0, 0.0]]);
    assert!(stuck.words(0.15).contains("outro controle"));
}

#[test]
fn o_teste_so_mede_a_alavanca_que_o_treino_le() {
    use sf6_core::input::bindings::{Binding, default_bindings, set_binding};
    use sf6_core::input::types::Control;
    let worn_right = [0.02, 0.0, -0.24, 0.0];
    let measure = |b| {
        let mut t = DriftTest::of(b);
        t.add(&worn_right);
        t.result()
    };
    // de fábrica só a alavanca esquerda anda: a direita gasta não pede zona morta maior
    let b = default_bindings();
    assert_eq!(measure(&b).offer(0.15), None);
    let both = set_binding(&b, Control::Left, Binding::Axis { axis: 2, sign: -1 });
    assert_eq!(measure(&both).offer(0.15), Some(0.3));
}
