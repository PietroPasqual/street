//! Tempos do jogo por golpe, em frames: até quando um normal cancela e quanto dura cada carga.
//! Conferidos na wiki SuperCombo em dezembro de 2026 (início + janela de cancelamento de 32 lutadores).
use super::types::Button;

/// Limite do aperto do normal ao aperto do cancelamento, pela força do botão. Fica acima da mediana de propósito:
/// na dúvida, o juiz aprova.
fn by_strength(button: Button) -> u32 {
    match button {
        Button::LP | Button::LK => 24,
        Button::MP | Button::MK => 30,
        Button::HP | Button::HK => 36,
    }
}

/// Normais que no jogo ainda cancelam depois do limite comum: início lento ou dois golpes.
/// O valor é o último frame em que o cancelamento pode sair, com 3 de folga.
const SLOW_NORMALS: [(&str, &str, u32); 35] = [
    ("arjun", "2HK", 47),
    ("arjun", "5HK", 47),
    ("arjun", "5HP", 38),
    ("blanka", "2MP", 34),
    ("blanka", "4MK", 36),
    ("cammy", "6HK", 41),
    ("chun-li", "2HP", 47),
    ("dee-jay", "4HK", 46),
    ("dee-jay", "6MK", 44),
    ("dhalsim", "4HP", 43),
    ("dhalsim", "4MP", 34),
    ("dhalsim", "5HK", 41),
    ("dhalsim", "5LK", 28),
    ("e-honda", "5HK", 47),
    ("guile", "3HK", 44),
    ("ingrid", "5HK", 42),
    ("ingrid", "6HP", 40),
    ("jamie", "4HP", 42),
    ("jamie", "5HK", 48),
    ("jp", "4MP", 35),
    ("jp", "6HK", 50),
    ("juri", "4HK", 53),
    ("juri", "6HP", 46),
    ("lily", "2HP", 45),
    ("lily", "6HP", 40),
    ("m-bison", "5HP", 52),
    ("manon", "5HP", 44),
    ("marisa", "6HK", 42),
    ("ryu", "4HK", 51),
    ("ryu", "6HK", 40),
    ("sagat", "4HP", 49),
    ("sagat", "5HK", 48),
    ("terry", "5HP", 40),
    ("yasmine", "4HK", 48),
    ("yasmine", "5MP", 37),
];

/// Até quantos frames depois do aperto o normal ainda cancela. `motion` vazio é o golpe em pé.
pub fn cancel_limit(fighter: Option<&str>, motion: &str, button: Button) -> u32 {
    let motion = if motion.is_empty() { "5" } else { motion };
    let slow = SLOW_NORMALS
        .iter()
        .find(|(id, normal, _)| Some(*id) == fighter && normal.strip_prefix(motion) == Some(button.id()));
    slow.map_or(by_strength(button), |(_, _, limit)| *limit)
}

/// Quanto segurar e até quanto depois de soltar o golpe de carga ainda sai.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Charge {
    pub hold: u32,
    pub keep: u32,
}

const fn charge(hold: u32, keep: u32) -> Charge {
    Charge { hold, keep }
}

/// Sem valor conhecido (os exercícios de movimento, por exemplo).
const COMMON: Charge = charge(40, 15);

/// (lutador, direção segurada, versão comum, versão OD).
const CHARGES: [(&str, char, Charge, Charge); 12] = [
    ("blanka", '4', charge(40, 10), charge(40, 10)),
    ("blanka", '2', charge(40, 12), charge(40, 12)),
    ("chun-li", '4', charge(50, 10), charge(45, 10)),
    ("chun-li", '2', charge(30, 12), charge(30, 12)),
    ("dee-jay", '4', charge(45, 10), charge(45, 10)),
    ("dee-jay", '2', charge(40, 12), charge(40, 12)),
    ("e-honda", '4', charge(40, 10), charge(40, 10)),
    ("e-honda", '2', charge(40, 12), charge(40, 12)),
    ("guile", '4', charge(45, 10), charge(45, 13)),
    ("guile", '2', charge(45, 12), charge(45, 15)),
    ("m-bison", '4', charge(45, 8), charge(45, 8)),
    ("m-bison", '2', charge(40, 10), charge(40, 10)),
];

/// A carga de um golpe do lutador; `od` é a versão com dois botões.
pub fn charge_of(fighter: Option<&str>, hold: char, od: bool) -> Charge {
    let known = CHARGES.iter().find(|(id, dir, ..)| Some(*id) == fighter && *dir == hold);
    known.map_or(COMMON, |&(_, _, plain, overdrive)| if od { overdrive } else { plain })
}
