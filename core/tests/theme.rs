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

/// Porcentagem de um token (`--nome: 35%`), na primeira vez que ele aparece no CSS.
fn pct(name: &str) -> f64 {
    let needle = format!("--{name}:");
    let at = CSS.find(&needle).unwrap_or_else(|| panic!("--{name} definido")) + needle.len();
    let value = CSS[at..].trim_start().split('%').next().unwrap().trim();
    value.parse::<f64>().unwrap_or_else(|_| panic!("--{name} em %")) / 100.0
}

#[test]
fn as_faixas_do_banner_nao_tiram_o_resumo_do_aa_em_nenhum_lutador() {
    let (tint, stripe) = (pct("tint"), pct("stripe"));
    for c in characters() {
        for base in [t("surface"), mix(&c.color, &t("bg"), tint)] {
            let under = mix(&c.color, &base, stripe);
            assert!(contrast(&t("text"), &under) >= 4.5, "{} ({})", c.name, c.color);
        }
    }
}

#[test]
fn o_texto_do_destaque_fica_aa_na_cor_de_qualquer_lutador() {
    let (tint, stripe) = (pct("hero-tint"), pct("hero-stripe"));
    for c in characters() {
        let base = mix(&c.color, &t("surface"), tint);
        for under in [base.clone(), mix(&c.color, &base, stripe)] {
            for fg in ["text", "soft"] {
                assert!(contrast(&t(fg), &under) >= 4.5, "--{fg} no destaque de {} ({})", c.name, c.color);
            }
        }
    }
}

#[test]
fn o_nome_branco_na_capa_dos_cards_fica_legivel_em_todo_lutador() {
    // nome grande (2 rem, peso 900): texto grande pede 3:1
    for stop in [pct("art-hi"), pct("art-lo")] {
        for c in characters() {
            let art = mix(&c.color, &t("bg"), stop);
            assert!(contrast("#ffffff", &art) >= 3.0, "{} ({}) a {stop}", c.name, c.color);
        }
    }
}

#[test]
fn texto_tem_contraste_aa_sobre_os_fundos() {
    for fg in ["text", "muted", "signal"] {
        for bg in ["bg", "rail", "surface", "surface-2"] {
            assert!(contrast(&t(fg), &t(bg)) >= 4.5, "--{fg} sobre --{bg}");
        }
    }
}

#[test]
fn texto_dos_botoes_tem_aa() {
    assert!(contrast(&t("bg"), &t("p1")) >= 4.5, "escuro sobre o magenta do principal");
    assert!(contrast(&t("bg"), &t("p1-2")) >= 4.5, "escuro sobre o magenta do hover");
    assert!(contrast("#ffffff", &t("green")) >= 4.5, "branco sobre o verde de aprendido");
    assert!(contrast("#ffffff", &t("green-2")) >= 4.5, "branco sobre o verde do hover");
    assert!(contrast(&t("text"), &t("surface-3")) >= 4.5, "claro sobre --surface-3");
    assert!(contrast(&t("bg"), &t("light")) >= 4.5, "escuro sobre o botão claro");
}

#[test]
fn o_respingo_do_acerto_nao_apaga_o_texto() {
    // o respingo é magenta a 24% de opacidade atrás do "Combo completo!" (verde) no painel
    let at = CSS.find("fill-opacity='.").expect("opacidade do respingo") + "fill-opacity='".len();
    let opacity: f64 = CSS[at..].split('\'').next().unwrap().parse().unwrap();
    let under = mix(&t("p1"), &t("surface"), opacity);
    assert!(contrast(&t("good"), &under) >= 4.5, "verde sobre o respingo");
}

#[test]
fn define_os_tokens_do_tema() {
    for name in
        ["p1", "p2", "signal", "soft", "art-hi", "art-lo", "hero-tint", "hero-stripe", "cut", "versus", "halftone"]
    {
        assert!(root().contains(&format!("--{name}:")), "--{name}");
    }
}
