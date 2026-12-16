use sf6_core::bridge::valid_codes;

fn v(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn aceita_nomes_de_tecla_normais() {
    assert!(valid_codes(&v(&["KeyA", "Space", "F2", "Digit1"])));
    assert!(valid_codes(&[]));
}

#[test]
fn recusa_listas_abusivas() {
    let many: Vec<String> = (0..200).map(|i| format!("Key{i}")).collect();
    assert!(!valid_codes(&many));
    assert!(!valid_codes(&v(&["Key A\n"])));
    assert!(!valid_codes(&v(&[""])));
    assert!(!valid_codes(&v(&[&"K".repeat(32)])));
}
