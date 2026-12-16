use sf6_core::legacy::{LegacyStorage, decode_entry, from_entries};

fn key(name: &str) -> Vec<u8> {
    let mut k = b"_file://\0\x01".to_vec();
    k.extend_from_slice(name.as_bytes());
    k
}

fn latin1(s: &str) -> Vec<u8> {
    let mut v = vec![1u8];
    v.extend(s.chars().map(|c| c as u32 as u8));
    v
}

fn utf16(s: &str) -> Vec<u8> {
    let mut v = vec![0u8];
    for u in s.encode_utf16() {
        v.extend_from_slice(&u.to_le_bytes());
    }
    v
}

#[test]
fn le_valor_latin1_com_acento() {
    let (k, v) = decode_entry(&key("sf6guia:progress"), &latin1("ken-combo-básico")).unwrap();
    assert_eq!(k, "sf6guia:progress");
    assert_eq!(v, "ken-combo-básico");
}

#[test]
fn le_valor_utf16() {
    let (_, v) = decode_entry(&key("sf6guia:bindings"), &utf16("seta → e ✓")).unwrap();
    assert_eq!(v, "seta → e ✓");
}

#[test]
fn ignora_outras_origens_e_metadados() {
    assert!(decode_entry(b"META:file://", b"\x08\x01").is_none());
    assert!(decode_entry(b"VERSION", b"1").is_none());
    let mut other = b"_https://exemplo\0\x01".to_vec();
    other.extend_from_slice(b"sf6guia:progress");
    assert!(decode_entry(&other, &latin1("{}")).is_none());
    assert!(decode_entry(&key("sf6guia:progress"), b"").is_none());
}

#[test]
fn junta_so_as_chaves_do_app() {
    let entries = vec![
        (key("outra:chave"), latin1("x")),
        (key("sf6guia:progress"), latin1("{\"learned\":[]}")),
        (key("sf6guia:bindings"), utf16("{}")),
    ];
    let got = from_entries(entries);
    assert_eq!(got, LegacyStorage { progress: Some("{\"learned\":[]}".into()), bindings: Some("{}".into()) });
}
