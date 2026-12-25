// Contraste, cores, tamanhos e raios dos temas, lidos do próprio CSS da interface.
use sf6_core::data::content_for;

const TOKENS: &str = include_str!("../../ui/styles/tokens.css");
const SHEETS: [(&str, &str); 7] = [
    ("base.css", include_str!("../../ui/styles/base.css")),
    ("controls.css", include_str!("../../ui/styles/controls.css")),
    ("window.css", include_str!("../../ui/styles/window.css")),
    ("arena-layout.css", include_str!("../../ui/styles/arena-layout.css")),
    ("combo-hud.css", include_str!("../../ui/styles/combo-hud.css")),
    ("panels.css", include_str!("../../ui/styles/panels.css")),
    ("signature.css", include_str!("../../ui/styles/signature.css")),
];
const GAMES: [&str; 6] = ["sf6", "tekken8", "ggst", "gbvsr", "2xko", "bbcf"];
const SURFACES: [&str; 3] = ["bg-canvas", "bg-surface", "bg-elevated"];
const KEYS: [&str; 14] =
    ["lp", "mp", "hp", "lk", "mk", "hk", "p", "k", "drive", "steel", "sp", "slash", "heavy", "dust"];

fn block(selector: &str) -> &'static str {
    let needle = format!("{selector} {{");
    let open = TOKENS.find(&needle).unwrap_or_else(|| panic!("{selector} em tokens.css")) + needle.len();
    let close = TOKENS[open..].find('}').unwrap() + open;
    &TOKENS[open..close]
}

fn declared(scope: &str, name: &str) -> Option<String> {
    let needle = format!("--{name}:");
    let at = scope.find(&needle)? + needle.len();
    Some(scope[at..].split(';').next().unwrap().trim().to_owned())
}

/// Valor do token no tema: o do jogo ou, na falta dele, o comum a todos.
fn value(game: &str, name: &str) -> String {
    declared(block(&format!("[data-game='{game}']")), name)
        .or_else(|| declared(block(":root"), name))
        .unwrap_or_else(|| panic!("--{name} em {game}"))
}

fn hex(game: &str, name: &str) -> String {
    let v = value(game, name);
    assert!(v.len() == 7 && v.starts_with('#'), "--{name} em {game} é hex: {v}");
    v
}

fn pct(name: &str) -> f64 {
    let v = declared(block(":root"), name).unwrap_or_else(|| panic!("--{name}"));
    v.trim_end_matches('%').parse::<f64>().unwrap_or_else(|_| panic!("--{name} em %: {v}")) / 100.0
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

fn assert_aa(game: &str, fg: &str, bg: &str, min: f64) {
    let c = contrast(&hex(game, fg), &hex(game, bg));
    assert!(c >= min, "--{fg} sobre --{bg} em {game}: {c:.2}");
}

#[test]
fn texto_tem_contraste_aa_sobre_os_fundos_de_todo_tema() {
    for game in GAMES {
        for bg in SURFACES {
            for fg in ["text", "soft", "muted", "accent", "accent-2", "accent-3", "link", "good", "bad", "warn"] {
                assert_aa(game, fg, bg, 4.5);
            }
        }
        for fg in ["text", "soft", "muted"] {
            assert_aa(game, fg, "bg-control", 4.5);
        }
    }
}

#[test]
fn cada_degrau_das_quatro_superficies_e_mais_claro_que_o_anterior() {
    for game in GAMES {
        let l = ["bg-canvas", "bg-surface", "bg-elevated", "bg-control"].map(|n| luminance(&hex(game, n)));
        assert!(l.windows(2).all(|w| w[1] > w[0]), "{game}: {l:?}");
    }
}

#[test]
fn foco_e_borda_dos_campos_se_destacam_do_fundo() {
    for game in GAMES {
        for bg in SURFACES {
            assert_aa(game, "line-field", bg, 3.0);
            assert_aa(game, "accent", bg, 3.0);
        }
    }
}

#[test]
fn texto_dos_botoes_tem_aa() {
    for game in GAMES {
        for plate in ["accent-fill", "accent-fill-hover", "accent-fill-press"] {
            assert_aa(game, "on-accent", plate, 4.5);
        }
        for plate in ["good-fill", "good-fill-hover"] {
            assert_aa(game, "white", plate, 4.5);
        }
        for plate in ["light", "white", "light-press"] {
            assert_aa(game, "on-light", plate, 4.5);
        }
        assert_aa(game, "text", "bg-control", 4.5);
    }
}

#[test]
fn o_brilho_de_metal_nao_apaga_a_letra_da_placa_acesa() {
    for game in GAMES {
        let sheen: Vec<f64> = value(game, "sheen-rgb").split(' ').map(|c| c.parse().unwrap()).collect();
        let shine = value(game, "sheen-a").parse::<f64>().unwrap();
        let fill = rgb(&hex(game, "accent-fill"));
        let lit: String =
            (0..3).map(|i| format!("{:02x}", (sheen[i] * shine + fill[i] * (1.0 - shine)).round() as u8)).collect();
        let v = contrast(&hex(game, "on-accent"), &format!("#{lit}"));
        assert!(v >= 4.5, "letra sobre o brilho da placa em {game}: {v:.2}");
    }
}

#[test]
fn o_item_escolhido_do_menu_e_a_barra_da_janela_tem_texto_aa() {
    for game in GAMES {
        let lit = mix(&hex(game, "accent"), &hex(game, "bg-control"), pct("nav-lit"));
        let v = contrast(&hex(game, "text"), &lit);
        assert!(v >= 4.5, "nome da tela atual no menu em {game}: {v:.2}");
        let bad = hex(game, "bad");
        for plate in [mix(&bad, "#000000", share("bad-press")), bad, hex(game, "good")] {
            let v = contrast(&hex(game, "key-ink"), &plate);
            assert!(v >= 4.5, "--key-ink sobre {plate} em {game}: {v:.2}");
        }
    }
}

/// Quanto da cor do jogo entra numa mistura comum aos temas: `color-mix(in srgb, var(--accent-2) 82%, black)`.
fn share(name: &str) -> f64 {
    let v = declared(TOKENS, name).unwrap_or_else(|| panic!("--{name}"));
    let before = v.split('%').next().unwrap();
    before.rsplit(' ').next().unwrap().parse::<f64>().unwrap_or_else(|_| panic!("--{name}: {v}")) / 100.0
}

#[test]
fn placas_de_lado_e_de_dominado_tem_letra_aa() {
    for game in GAMES {
        for side in ["side-1", "side-2"] {
            assert_aa(game, "key-ink", side, 4.5);
            assert_aa(game, side, "bg-surface", 4.5);
        }
        let (ink, metal) = (hex(game, "key-ink"), hex(game, "accent-2"));
        let light = mix(&metal, "#ffffff", share("medal-light"));
        let dark = mix(&metal, "#000000", share("medal-dark"));
        for tone in [light, metal, dark] {
            assert!(contrast(&ink, &tone) >= 4.5, "Dominado em {game} sobre {tone}: {:.2}", contrast(&ink, &tone));
        }
    }
}

#[test]
fn todo_botao_de_ataque_tem_texto_aa_e_se_destaca_do_cartao() {
    for game in GAMES {
        for key in KEYS {
            let key = format!("key-{key}");
            assert_aa(game, "key-ink", &key, 4.5);
            assert_aa(game, &key, "bg-surface", 3.0);
        }
        assert_aa(game, "key-ink", "light", 4.5);
    }
}

#[test]
fn cada_forca_e_cada_botao_tem_a_propria_cor() {
    let distinct = |game: &str, keys: &[&str]| {
        let colors: std::collections::HashSet<_> = keys.iter().map(|k| hex(game, &format!("key-{k}"))).collect();
        assert_eq!(colors.len(), keys.len(), "{game}: {keys:?}");
    };
    distinct("sf6", &["lp", "mp", "hp", "drive", "sp"]);
    distinct("tekken8", &["lp", "hp", "lk", "hk"]);
    distinct("ggst", &["p", "k", "slash", "heavy", "dust"]);
    distinct("gbvsr", &["lk", "mp", "heavy", "dust", "slash", "drive"]);
    distinct("2xko", &["lk", "mp", "heavy", "k", "hk", "p"]);
    distinct("bbcf", &["lp", "mp", "hp", "dust"]);
}

#[test]
fn super_art_e_marcas_tracejadas_tem_texto_aa() {
    for game in GAMES {
        for stop in ["accent-2", "accent-3"] {
            assert_aa(game, "key-ink", stop, 4.5);
        }
        for bg in SURFACES {
            assert_aa(game, "key-drive", bg, 4.5);
            assert_aa(game, "warn", bg, 4.5);
        }
    }
}

#[test]
fn o_texto_do_palco_fica_aa_em_todo_lutador() {
    // pior caso somado: tinta do lutador, faixa diagonal e o nome gigante passando por trás
    let (tint, stripe, mark, chip) = (pct("stage-tint"), pct("stage-stripe"), pct("stage-mark"), pct("stage-chip"));
    for game in GAMES {
        for c in content_for(game).characters() {
            for base in [hex(game, "bg-surface"), mix(&c.color, &hex(game, "bg-canvas"), tint)] {
                let under = mix("#ffffff", &mix(&c.color, &base, stripe), mark);
                let v = contrast(&hex(game, "text"), &under);
                assert!(v >= 4.5, "--text no palco de {} ({}) em {game}: {v:.2}", c.name, c.color);
                let label = mix(&hex(game, "bg-canvas"), &under, chip);
                for fg in ["text", "good", "warn", "bad"] {
                    let v = contrast(&hex(game, fg), &label);
                    assert!(v >= 4.5, "--{fg} na etiqueta de {} ({}) em {game}: {v:.2}", c.name, c.color);
                }
            }
        }
    }
}

#[test]
fn o_verde_do_acerto_fica_aa_sobre_o_respingo() {
    for game in GAMES {
        for side in ["side-1", "side-2"] {
            let under = mix(&hex(game, side), &hex(game, "bg-surface"), pct("splat"));
            let v = contrast(&hex(game, "good"), &under);
            assert!(v >= 4.5, "--good sobre o respingo de --{side} em {game}: {v:.2}");
        }
    }
}

#[test]
fn o_texto_do_destaque_fica_aa_na_cor_de_qualquer_lutador() {
    let (tint, stripe) = (pct("hero-tint"), pct("hero-stripe"));
    for game in GAMES {
        let mut colors: Vec<(String, String)> =
            content_for(game).characters().iter().map(|c| (c.name.clone(), c.color.clone())).collect();
        colors.push(("sem lutador".into(), hex(game, "accent")));
        for (name, color) in colors {
            let base = mix(&color, &hex(game, "bg-surface"), tint);
            for under in [base.clone(), mix(&color, &base, stripe)] {
                for fg in ["text", "soft"] {
                    let v = contrast(&hex(game, fg), &under);
                    assert!(v >= 4.5, "--{fg} no destaque de {name} ({color}) em {game}: {v:.2}");
                }
            }
        }
    }
}

#[test]
fn o_nome_branco_na_capa_dos_cards_fica_legivel_em_todo_lutador() {
    // nome grande (2 rem, peso 900): texto grande pede 3:1
    for stop in [pct("art-hi"), pct("art-lo")] {
        for game in GAMES {
            for c in content_for(game).characters() {
                let art = mix(&c.color, &hex(game, "bg-canvas"), stop);
                let v = contrast("#ffffff", &art);
                assert!(v >= 3.0, "{} ({}) a {stop} em {game}: {v:.2}", c.name, c.color);
            }
        }
    }
}

#[test]
fn o_nome_e_o_contador_do_elenco_ficam_legiveis_sobre_qualquer_retrato() {
    // o retrato pode ter branco puro embaixo do texto; quem garante a leitura é o degradê escuro
    for game in GAMES {
        let canvas = hex(game, "bg-canvas");
        let name = mix(&canvas, "#ffffff", pct("veil-name"));
        let meta = mix(&canvas, "#ffffff", pct("veil-meta"));
        assert!(contrast("#ffffff", &name) >= 3.0, "nome em {game}: {:.2}", contrast("#ffffff", &name));
        for fg in ["text", "soft", "good", "warn", "bad"] {
            let v = contrast(&hex(game, fg), &meta);
            assert!(v >= 4.5, "--{fg} no pé do cartão em {game}: {v:.2}");
        }
    }
}

#[test]
fn a_janela_compacta_fica_legivel_sobre_qualquer_cena_do_jogo() {
    use sf6_core::hud::MIN_OPACITY;
    let [r, g, b] = [0, 1, 2].map(|i| {
        let hud = declared(block(":root"), "hud-rgb").unwrap();
        hud.split(' ').nth(i).unwrap().parse::<u8>().unwrap()
    });
    // o pior caso: fundo no mínimo permitido, por cima de uma tela toda branca
    let behind = mix(&format!("#{r:02x}{g:02x}{b:02x}"), "#ffffff", f64::from(MIN_OPACITY) / 100.0);
    for game in GAMES {
        for token in ["text", "soft", "good-soft", "bad-soft"] {
            let fg = hex(game, token);
            assert!(contrast(&fg, &behind) >= 4.5, "--{token} em {game} sobre {behind}");
        }
    }
}

#[test]
fn canais_rgb_batem_com_a_cor() {
    for game in GAMES {
        for name in ["accent", "accent-2", "accent-3", "side-1", "side-2", "good", "bad", "warn"] {
            let [r, g, b] = rgb(&hex(game, name));
            assert_eq!(value(game, &format!("{name}-rgb")), format!("{r} {g} {b}"), "--{name}-rgb em {game}");
        }
        let [r, g, b] = rgb(&hex(game, "bg-canvas"));
        assert_eq!(value(game, "canvas-rgb"), format!("{r} {g} {b}"), "--canvas-rgb em {game}");
    }
}

#[test]
fn todo_tema_define_os_mesmos_tokens() {
    let names = |game: &str| {
        let mut list: Vec<String> = block(&format!("[data-game='{game}']"))
            .lines()
            .filter_map(|l| l.trim().strip_prefix("--")?.split(':').next().map(str::to_owned))
            .collect();
        list.sort();
        list
    };
    for game in &GAMES[1..] {
        assert_eq!(names(game), names(GAMES[0]), "{game}");
    }
}

#[test]
fn nenhuma_cor_hex_fora_de_tokens() {
    for (file, css) in SHEETS {
        for (i, line) in css.lines().enumerate() {
            let found = line.match_indices('#').any(|(at, _)| {
                let digits = line[at + 1..].chars().take_while(char::is_ascii_hexdigit).count();
                let next = line[at + 1 + digits..].chars().next();
                [3, 4, 6, 8].contains(&digits) && !next.is_some_and(|c| c.is_ascii_alphanumeric() || c == '-')
            });
            assert!(!found, "{file}:{}: {line}", i + 1);
        }
    }
}

/// As declarações de uma folha, sem os comentários: a linha, o nome e o valor.
fn declarations(css: &str) -> Vec<(usize, String, String)> {
    let mut clean = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(open) = rest.find("/*") {
        let close = rest[open..].find("*/").map_or(rest.len(), |c| open + c + 2);
        clean.push_str(&rest[..open]);
        clean.extend(rest[open..close].chars().filter(|c| *c == '\n'));
        rest = &rest[close..];
    }
    clean.push_str(rest);
    let (mut line, mut out) = (1, Vec::new());
    for piece in clean.split_inclusive(['{', '}', ';']) {
        let start = line + piece.chars().take_while(|c| c.is_whitespace()).filter(|c| *c == '\n').count();
        line += piece.matches('\n').count();
        if let Some((name, value)) =
            piece.trim_end_matches(['}', ';']).split_once(':').filter(|_| !piece.ends_with('{'))
        {
            out.push((start, name.trim().to_owned(), value.trim().to_owned()));
        }
    }
    out
}

/// Tamanho de letra que não veio da escala: só passa o que cresce com a própria letra ou com o lugar onde ela está.
fn loose_size(value: &str) -> bool {
    let size = value.split(" / ").next().unwrap();
    let scaled = ["clamp(", "min(", "max(", "calc("].iter().any(|f| size.contains(f))
        && ["cq", "vh", "vw", "var(--"].iter().any(|u| size.contains(u));
    let relative = size.split(' ').any(|w| w.strip_suffix("em").is_some_and(|n| n.parse::<f64>().is_ok()));
    !(size.contains("var(--f-")
        || size.contains("var(--mark)")
        || scaled
        || relative
        || value == "inherit"
        || value == "0")
}

fn loose_radius(value: &str) -> bool {
    let tokens = value.replace("calc(", " ").replace(['(', ')', '/', '*', '+'], " ");
    let known = |w: &str| {
        w == "var" || w.starts_with("--") || ["0", "50%", "inherit", "-"].contains(&w) || w.parse::<f64>().is_ok()
    };
    let own = value.contains("var(--") || ["0", "50%", "inherit"].contains(&value);
    !own || (!value.contains("calc(") && !tokens.split_whitespace().all(known))
}

#[test]
fn nenhum_tamanho_de_letra_nem_raio_solto() {
    for (file, css) in SHEETS {
        for (line, name, value) in declarations(css) {
            // o tamanho de que todos os outros dependem
            if file == "base.css" && value.starts_with("400 1rem / 1.5") {
                continue;
            }
            let loose = match name.as_str() {
                "font-size" | "font" => loose_size(&value),
                n if n.ends_with("radius") => loose_radius(&value),
                _ => false,
            };
            assert!(!loose, "{file}:{line}: {name}: {value}");
        }
    }
}

#[test]
fn a_regra_de_tamanho_e_raio_reconhece_o_que_e_solto() {
    for solta in ["1.1rem", "13px", "700 0.95rem / 1 var(--display)", "clamp(1rem, 2rem, 3rem)"] {
        assert!(loose_size(solta), "{solta}");
    }
    for certa in ["var(--f-3)", "0.8em", "900 clamp(3.4rem, 10cqi, 7rem) / 0.9 var(--display)", "inherit"] {
        assert!(!loose_size(certa), "{certa}");
    }
    for solto in ["4px", "0.5rem", "var(--r-control) 6px"] {
        assert!(loose_radius(solto), "{solto}");
    }
    for certo in ["var(--r-plate)", "0 0 var(--r-card) var(--r-card)", "calc(var(--r-control) + 3px)", "50%", "inherit"]
    {
        assert!(!loose_radius(certo), "{certo}");
    }
    let achadas = declarations("a { /* font-size: 9px;\n */ color: red;\n  border-radius: 4px }");
    assert_eq!(achadas.last().unwrap(), &(3, "border-radius".into(), "4px".into()));
}

#[test]
fn todo_token_usado_existe() {
    let defined = |name: &str| {
        let needle = format!("--{name}:");
        TOKENS.contains(&needle)
            || SHEETS.iter().any(|(_, css)| css.contains(&needle) || css.contains(&format!("@property --{name} ")))
    };
    let from_markup = ["at", "fighter", "ambient", "i", "len", "letters", "d", "v", "n"];
    for (file, css) in SHEETS.iter().chain([&("tokens.css", TOKENS)]) {
        for (at, _) in css.match_indices("var(--") {
            let name: String = css[at + 6..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
            assert!(defined(&name) || from_markup.contains(&name.as_str()), "{file}: --{name}");
        }
    }
}

/// Sem animação presa à rolagem (WebKitGTK), o esmaecido das pontas da fita ficaria parado no lado errado.
#[test]
fn a_ponta_esmaecida_da_fita_so_vale_onde_ha_animacao_por_rolagem() {
    let css = SHEETS.iter().find(|(name, _)| *name == "signature.css").unwrap().1;
    let guard = css.find("@supports (animation-timeline: scroll(self inline))").expect("a guarda do @supports");
    let masks: Vec<usize> = css.match_indices("var(--fade-l), black").map(|(at, _)| at).collect();
    assert_eq!(masks.len(), 1);
    assert!(masks[0] > guard && css[guard..masks[0]].matches('}').count() == 0, "a máscara fica dentro do @supports");
}
