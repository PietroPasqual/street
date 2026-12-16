// Contraste do tema, lido do próprio CSS da interface (mesmas regras da versão anterior).
use sf6_core::data::characters;

const CSS: &str = include_str!("../../ui/styles.css");

fn root() -> &'static str {
    let start = CSS.find(":root").expect(":root");
    let open = CSS[start..].find('{').unwrap() + start + 1;
    let close = CSS[open..].find('}').unwrap() + open;
    &CSS[open..close]
}

fn token(name: &str) -> Option<String> {
    let needle = format!("--{name}:");
    let at = root().find(&needle)? + needle.len();
    let rest = root()[at..].trim_start();
    let hex: String = rest.chars().take(7).collect();
    (hex.len() == 7 && hex.starts_with('#') && hex[1..].chars().all(|c| c.is_ascii_hexdigit())).then_some(hex)
}

fn rgb(hex: &str) -> [f64; 3] {
    [1, 3, 5].map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap() as f64)
}

fn luminance(hex: &str) -> f64 {
    let [r, g, b] = rgb(hex).map(|c| {
        let c = c / 255.0;
        if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn contrast(a: &str, b: &str) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    let (hi, lo) = if x > y { (x, y) } else { (y, x) };
    (hi + 0.05) / (lo + 0.05)
}

fn mix(a: &str, b: &str, pa: f64) -> String {
    let (ca, cb) = (rgb(a), rgb(b));
    let parts: Vec<String> =
        (0..3).map(|i| format!("{:02x}", (ca[i] * pa + cb[i] * (1.0 - pa)).round() as u8)).collect();
    format!("#{}", parts.concat())
}

fn t(name: &str) -> String {
    token(name).unwrap_or_else(|| panic!("--{name} definido em hex"))
}

#[test]
fn as_faixas_do_banner_nao_tiram_o_resumo_do_aa_em_nenhum_lutador() {
    let at = CSS.find("--stripe:").expect("--stripe definido") + "--stripe:".len();
    let stripe: f64 = CSS[at..].trim_start().split('%').next().unwrap().trim().parse().expect("--stripe em %");
    for c in characters() {
        for base in [t("panel"), mix(&c.color, &t("asphalt"), 0.34)] {
            let under = mix(&c.color, &base, stripe / 100.0);
            assert!(contrast(&t("text"), &under) >= 4.5, "{} ({})", c.name, c.color);
        }
    }
}

#[test]
fn texto_tem_contraste_aa_sobre_os_fundos() {
    for fg in ["text", "muted"] {
        for bg in ["asphalt", "panel"] {
            assert!(contrast(&t(fg), &t(bg)) >= 4.5, "--{fg} sobre --{bg}");
        }
    }
}

#[test]
fn texto_dos_botoes_tem_aa() {
    assert!(contrast(&t("asphalt"), &t("sign")) >= 4.5, "escuro sobre amarelo");
    assert!(contrast(&t("text"), &t("panel-2")) >= 4.5, "claro sobre --panel-2");
    assert!(contrast(&t("asphalt"), &t("kick")) >= 4.5, "escuro sobre ciano");
}

#[test]
fn define_os_tokens_do_tema() {
    for name in ["neon-a", "neon-b", "chamfer"] {
        assert!(root().contains(&format!("--{name}:")), "--{name}");
    }
}
