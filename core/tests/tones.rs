use std::f64::consts::TAU;

use sf6_core::tones::{Tone, samples};

const RATE: u32 = 48_000;

/// Quanto uma frequência pesa no som (Goertzel), para conferir o timbre sem ouvir.
fn weight(sound: &[f32], hz: f64) -> f64 {
    let step = TAU * hz / f64::from(RATE);
    let (re, im) = sound.iter().enumerate().fold((0.0, 0.0), |(re, im), (n, &s)| {
        let a = step * n as f64;
        (re + f64::from(s) * a.cos(), im + f64::from(s) * a.sin())
    });
    re.hypot(im) / sound.len() as f64
}

fn seconds(tone: Tone) -> f64 {
    samples(tone, RATE).len() as f64 / f64::from(RATE)
}

#[test]
fn os_tres_sons_sao_curtos_e_o_clique_e_o_mais_curto() {
    assert!(seconds(Tone::Step) <= 0.04, "clique {}", seconds(Tone::Step));
    assert!(seconds(Tone::Miss) <= 0.26, "pulso {}", seconds(Tone::Miss));
    assert!(seconds(Tone::Combo) <= 0.45, "acorde {}", seconds(Tone::Combo));
    assert!(seconds(Tone::Step) < seconds(Tone::Miss) && seconds(Tone::Miss) < seconds(Tone::Combo));
}

#[test]
fn nenhum_som_estoura_nem_passa_do_volume_sutil() {
    for tone in Tone::ALL {
        let peak = samples(tone, RATE).iter().fold(0.0f32, |p, s| p.max(s.abs()));
        assert!((0.12..=0.35).contains(&peak), "{tone:?}: pico {peak}");
    }
}

#[test]
fn todo_som_comeca_e_termina_em_silencio_para_nao_estalar() {
    for tone in Tone::ALL {
        let s = samples(tone, RATE);
        assert!(s[0].abs() < 0.01, "{tone:?} começa em {}", s[0]);
        assert!(s[s.len() - 1].abs() < 0.01, "{tone:?} termina em {}", s[s.len() - 1]);
    }
}

#[test]
fn o_acorde_tem_as_notas_do_acorde_e_o_erro_e_grave() {
    let chord = samples(Tone::Combo, RATE);
    for note in [523.25, 659.26, 783.99] {
        assert!(weight(&chord, note) > weight(&chord, note * 1.12) * 3.0, "{note} Hz não se destaca");
    }
    let miss = samples(Tone::Miss, RATE);
    assert!(weight(&miss, 100.0) > weight(&miss, 440.0) * 10.0);
    let click = samples(Tone::Step, RATE);
    assert!(weight(&click, 1850.0) > weight(&miss, 1850.0) * 10.0, "o clique é seco e agudo perto do pulso");
}

#[test]
fn a_taxa_da_placa_de_som_muda_o_tamanho_e_nao_a_duracao() {
    for tone in Tone::ALL {
        let (a, b) = (samples(tone, 44_100).len() as f64 / 44_100.0, samples(tone, 48_000).len() as f64 / 48_000.0);
        assert!((a - b).abs() < 0.001, "{tone:?}: {a} e {b}");
    }
}
