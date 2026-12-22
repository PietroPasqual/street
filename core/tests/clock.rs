use sf6_core::clock::ClockSync;

/// A casca contou a partir de outro zero: 10 s a menos que a página.
const APART: f64 = 10_000.0;

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6, "{a} devia ser {b}");
}

#[test]
fn a_demora_da_entrega_nao_estica_o_intervalo_entre_dois_golpes() {
    let mut clock = ClockSync::default();
    // a leitura do teclado ligou e o aviso chegou em 1 ms
    clock.convert(0.0, APART + 1.0);
    let first = clock.convert(1_000.0, APART + 1_003.0);
    let second = clock.convert(1_200.0, APART + 1_290.0);
    close(second - first, 200.0);
}

#[test]
fn um_aviso_mais_rapido_melhora_a_conta_e_nunca_cai_no_futuro() {
    let mut clock = ClockSync::default();
    close(clock.convert(0.0, APART + 40.0), APART + 40.0);
    close(clock.convert(100.0, APART + 102.0), APART + 102.0);
    // daqui em diante vale a melhor medida
    close(clock.convert(200.0, APART + 230.0), APART + 202.0);
}

#[test]
fn depois_de_o_computador_dormir_a_conta_recomeca() {
    let mut clock = ClockSync::default();
    clock.convert(0.0, APART);
    let slept = 60_000.0;
    close(clock.convert(100.0, APART + 100.0 + slept), APART + 100.0 + slept);
    close(clock.convert(300.0, APART + 305.0 + slept), APART + 300.0 + slept);
}

#[test]
fn um_travamento_longo_nao_estraga_a_conta_para_sempre() {
    let mut clock = ClockSync::default();
    clock.convert(0.0, APART);
    clock.convert(100.0, APART + 900.0);
    close(clock.convert(1_000.0, APART + 1_000.0), APART + 1_000.0);
    close(clock.convert(1_100.0, APART + 1_110.0), APART + 1_100.0);
}

#[test]
fn hora_estragada_vira_a_da_chegada() {
    let mut clock = ClockSync::default();
    close(clock.convert(f64::NAN, 50.0), 50.0);
    close(clock.convert(0.0, APART), APART);
}
