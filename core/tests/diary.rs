//! O diário das lutas: o que fica guardado de uma revisão.
use sf6_core::diary::{Diary, FightNote, FightResult, KEEP_NOTES, TAGS, load_diary, save_diary};

fn note(day: i32) -> FightNote {
    FightNote {
        day,
        combo: "ryu-poke".into(),
        opponent: "ken".into(),
        result: Some(FightResult::Win),
        tags: vec![TAGS[0].0.into()],
        attempts: 5,
        hits: 3,
        worst: Some(1),
    }
}

#[test]
fn guarda_e_le_de_volta() {
    let mut d = Diary::default();
    d.add(note(10));
    d.add(FightNote { result: None, tags: vec![], opponent: String::new(), worst: None, ..note(11) });
    assert_eq!(load_diary(Some(&save_diary(&d))), d);
}

#[test]
fn guarda_so_as_ultimas_lutas() {
    let mut d = Diary::default();
    (0..KEEP_NOTES as i32 + 3).for_each(|day| d.add(note(day)));
    assert_eq!((d.notes().len(), d.notes()[0].day), (KEEP_NOTES, 3));
}

#[test]
fn apaga_uma_luta() {
    let mut d = Diary::default();
    [1, 2, 3].into_iter().for_each(|day| d.add(note(day)));
    d.remove(1);
    d.remove(9);
    assert_eq!(d.notes().iter().map(|n| n.day).collect::<Vec<_>>(), [1, 3]);
}

#[test]
fn arquivo_mexido_a_mao_perde_so_o_que_esta_errado() {
    for raw in [None, Some("não é json"), Some("[]"), Some(r#"{"notes":3}"#)] {
        assert_eq!(load_diary(raw), Diary::default());
    }
    let long = "x".repeat(500);
    let raw = format!(
        r#"{{"notes":[
            {{"day":1,"combo":"a","tags":["inventada","{}"],"attempts":2,"hits":1}},
            {{"day":2,"combo":"b","attempts":1,"hits":9}},
            {{"day":3,"combo":"{long}","attempts":1,"hits":1}},
            {{"day":4,"combo":"c","result":"perfeito","attempts":1,"hits":1}},
            "lixo"
        ]}}"#,
        TAGS[1].0
    );
    let d = load_diary(Some(&raw));
    assert_eq!(d.notes().iter().map(|n| n.day).collect::<Vec<_>>(), [1]);
    assert_eq!(d.notes()[0].tags, [TAGS[1].0]);
}
