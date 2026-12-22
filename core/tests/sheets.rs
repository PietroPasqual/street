use sf6_core::sheets::{
    Answer, MAX_REMINDERS, MAX_SHEETS, Pair, Replay, Sheet, Sheets, Source, clock_label, read_clock, read_replay,
    video_url,
};

fn sheet() -> Sheet {
    Sheet {
        reminders: vec!["Ele gosta de pular no canto".into()],
        answers: vec![Answer { theirs: "236KK".into(), mine: "623HP".into(), modern: false, note: "na defesa".into() }],
        replays: vec![read_replay("https://youtu.be/dQw4w9WgXcQ?t=252", "", "safejump no canto", true).unwrap()],
    }
}

#[test]
fn guarda_cada_par_e_le_so_o_que_foi_aberto() {
    let (ken, geral) = (Pair::new("sf6", "ryu", "ken"), Pair::new("sf6", "ryu", ""));
    let mut s = Sheets::load(None);
    assert!(s.put(&ken, sheet()));
    assert!(s.put(&geral, Sheet { reminders: vec!["Respirar".into()], ..Sheet::default() }));
    let back = Sheets::load(Some(&s.save()));
    assert_eq!(back, s);
    assert_eq!(back.open(&ken), sheet());
    assert_eq!(back.open(&Pair::new("sf6", "ken", "ryu")), Sheet::default());
    assert_eq!(back.pairs("sf6").len(), 2);
    assert!(back.pairs("ggst").is_empty());
    // apagar a última linha apaga a ficha
    s.put(&geral, Sheet::default());
    assert_eq!(s.pairs("sf6"), vec![ken]);
}

#[test]
fn linha_estragada_sai_e_o_resto_fica() {
    let raw = r#"{"sheets":{
        "sf6/ryu/ken":{"reminders":["a\u0000b\u202e",7,"","2","3","4","5","6"],
            "answers":[{"theirs":"5HP"},{"theirs":"5HP","mine":"DI"}],
            "replays":[{"youtube":"../../x"},{"cfn":"abc"},{"cfn":"ABC123XYZ","at":9999999},{"outro":"x"}]},
        "sf6/ryu":{"reminders":["x"]},
        "sf6/../ken":{"reminders":["x"]}}}"#;
    let s = Sheets::load(Some(raw));
    assert_eq!(s.len(), 1);
    let sheet = s.open(&Pair::new("sf6", "ryu", "ken"));
    assert_eq!(sheet.reminders, ["a b", "2", "3", "4", "5"]);
    assert_eq!(sheet.reminders.len(), MAX_REMINDERS);
    assert_eq!(sheet.answers.len(), 1);
    assert_eq!(sheet.replays, [Replay { source: Source::Cfn("ABC123XYZ".into()), at: None, note: String::new() }]);
    for bad in ["", "[]", "{}", r#"{"sheets":[]}"#, r#"{"sheets":null}"#] {
        assert!(Sheets::load(Some(bad)).is_empty(), "{bad}");
    }
}

#[test]
fn fichas_tem_teto() {
    let mut s = Sheets::default();
    for i in 0..MAX_SHEETS {
        assert!(s.put(&Pair::new("sf6", "ryu", &format!("r{i}")), sheet()));
    }
    assert!(!s.put(&Pair::new("sf6", "ryu", "ken"), sheet()));
    // uma que já existe continua editável
    assert!(s.put(&Pair::new("sf6", "ryu", "r0"), sheet()));
}

#[test]
fn momento_do_video() {
    for (text, secs) in [("04:12", 252), ("4:12", 252), ("1:02:03", 3723), ("90:00", 5400), (" 00:05 ", 5)] {
        assert_eq!(read_clock(text), Some(secs), "{text}");
    }
    for bad in ["", "12", "4:60", "4:1x", ":12", "4:", "1:2:3:4", "-1:00", "+1:00", "9999:00"] {
        assert_eq!(read_clock(bad), None, "{bad}");
    }
    assert_eq!(clock_label(252), "04:12");
    assert_eq!(clock_label(3723), "1:02:03");
}

#[test]
fn so_entra_link_https_do_youtube() {
    let id = |link: &str| match read_replay(link, "", "", true).unwrap() {
        Replay { source: Source::Youtube(id), at, .. } => (id, at),
        r => panic!("{r:?}"),
    };
    let video = "dQw4w9WgXcQ".to_owned();
    assert_eq!(id("https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=4m12s"), (video.clone(), Some(252)));
    assert_eq!(id("https://m.youtube.com/watch?list=x&v=dQw4w9WgXcQ"), (video.clone(), None));
    assert_eq!(id("HTTPS://YouTube.com/shorts/dQw4w9WgXcQ?feature=share"), (video.clone(), None));
    assert_eq!(id("https://youtube.com/live/dQw4w9WgXcQ?t=1h2m3s"), (video.clone(), Some(3723)));
    assert_eq!(id("https://youtu.be/dQw4w9WgXcQ?si=abc&t=30"), (video, Some(30)));
    for bad in [
        "http://youtu.be/dQw4w9WgXcQ",
        "javascript:alert(1)",
        "file:///etc/passwd",
        "https://youtube.com.exemplo.com/watch?v=dQw4w9WgXcQ",
        "https://youtube.com@exemplo.com/watch?v=dQw4w9WgXcQ",
        "https://youtube.com:8080/watch?v=dQw4w9WgXcQ",
        "https://exemplo.com/?u=https://youtu.be/dQw4w9WgXcQ",
        "https://www.youtube.com/@canal",
        "https://www.youtube.com/watch?v=curto",
        "https://youtu.be/dQw4w9WgXc\"",
        "https://",
        "ção://youtu.be/dQw4w9WgXcQ",
        "",
    ] {
        assert!(read_replay(bad, "", "", true).is_err(), "{bad}");
    }
    // o momento digitado vale mais que o do link
    assert_eq!(read_replay("https://youtu.be/dQw4w9WgXcQ?t=30", "04:12", "", true).unwrap().at, Some(252));
    assert!(read_replay("https://youtu.be/dQw4w9WgXcQ", "quatro", "", true).is_err());
}

#[test]
fn codigo_do_cfn_so_no_street_fighter() {
    let r = read_replay(" abc123xyz ", "", "", true).unwrap();
    assert_eq!(r.source, Source::Cfn("ABC123XYZ".into()));
    assert!(read_replay("abc123xyz", "", "", false).is_err());
    assert!(read_replay("abc123", "", "", true).unwrap_err().contains("9 letras e números"));
}

#[test]
fn o_endereco_e_montado_pelo_app() {
    assert_eq!(video_url("dQw4w9WgXcQ", Some(252)).unwrap(), "https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=252s");
    assert_eq!(video_url("dQw4w9WgXcQ", None).unwrap(), "https://www.youtube.com/watch?v=dQw4w9WgXcQ");
    for bad in ["", "dQw4w9WgXc&", "dQw4w9WgXcQQ", "--calc.exe x"] {
        assert_eq!(video_url(bad, None), None, "{bad}");
    }
}
