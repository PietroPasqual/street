use std::sync::{Arc, Mutex};
use std::time::Duration;

use sf6_core::hud::{Mode, Monitor, Place};
use sf6_guia_lib::hid::{Range, generic_pad, is_sony, is_xinput, pad_name, sony_pad};
use sf6_guia_lib::keyboard::Filter;
use sf6_guia_lib::pads::{Pad, Pads, XINPUT_NAME, Zone, calm, xinput_pad};
use sf6_guia_lib::window::{Bounds, CompactState, Frame, toggle_compact};

fn codes(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn filtro_ignora_tecla_fora_da_lista() {
    let mut f = Filter::default();
    f.set_allowed(&codes(&["KeyU"]));
    assert!(!f.accept("KeyZ", true));
    assert!(f.accept("KeyU", true));
}

#[test]
fn filtro_ignora_repeticao_e_soltar_sem_apertar() {
    let mut f = Filter::default();
    f.set_allowed(&codes(&["KeyU"]));
    assert!(!f.accept("KeyU", false));
    assert!(f.accept("KeyU", true));
    assert!(!f.accept("KeyU", true));
    assert!(f.accept("KeyU", false));
    assert!(!f.accept("KeyU", false));
}

#[test]
fn filtro_vazio_depois_de_parar() {
    let mut f = Filter::default();
    f.set_allowed(&codes(&["KeyU"]));
    assert!(f.accept("KeyU", true));
    f.clear();
    assert!(!f.accept("KeyU", false));
    assert!(!f.accept("KeyU", true));
}

#[cfg(not(windows))]
#[test]
fn botoes_no_mapeamento_padrao() {
    use gilrs::Button;
    use sf6_guia_lib::pads::button_index;
    let expected = [
        (Button::South, 0),
        (Button::East, 1),
        (Button::West, 2),
        (Button::North, 3),
        (Button::LeftTrigger, 4),
        (Button::RightTrigger, 5),
        (Button::LeftTrigger2, 6),
        (Button::RightTrigger2, 7),
        (Button::Select, 8),
        (Button::Start, 9),
        (Button::LeftThumb, 10),
        (Button::RightThumb, 11),
        (Button::DPadUp, 12),
        (Button::DPadDown, 13),
        (Button::DPadLeft, 14),
        (Button::DPadRight, 15),
    ];
    for (b, i) in expected {
        assert_eq!(button_index(b), Some(i), "{b:?}");
    }
    assert_eq!(button_index(Button::Unknown), None);
}

#[cfg(not(windows))]
#[test]
fn eixo_y_invertido() {
    use gilrs::Axis;
    use sf6_guia_lib::pads::axis_index;
    assert_eq!(axis_index(Axis::LeftStickX), Some((0, 1.0)));
    assert_eq!(axis_index(Axis::LeftStickY), Some((1, -1.0)));
    assert_eq!(axis_index(Axis::RightStickX), Some((2, 1.0)));
    assert_eq!(axis_index(Axis::RightStickY), Some((3, -1.0)));
    assert_eq!(axis_index(Axis::Unknown), None);
}

const NORMAL: Bounds = Bounds { x: 10, y: 20, width: 1280, height: 800, maximized: false };

#[test]
fn compacta_guarda_e_restaura_o_tamanho() {
    let mut s = CompactState::default();
    s.enter(NORMAL);
    assert_eq!(s.leave(), Some(NORMAL));
    assert_eq!(s.leave(), None);
}

#[test]
fn entrar_duas_vezes_nao_perde_o_tamanho_original() {
    let mut s = CompactState::default();
    s.enter(NORMAL);
    s.enter(Bounds { x: 0, y: 0, width: 560, height: 110, maximized: false });
    assert_eq!(s.leave(), Some(NORMAL));
}

#[test]
fn xinput_no_mapeamento_padrao() {
    // A + RB + direcional para cima; LT passou do limite, RT não; analógico esquerdo todo para cima
    let p: Pad = xinput_pad(0x1000 | 0x0200 | 0x0001, 31, 30, [0, 32767, 0, -32768]);
    assert_eq!(p.name, XINPUT_NAME);
    let on: Vec<usize> = p.buttons.iter().enumerate().filter(|(_, b)| **b).map(|(i, _)| i).collect();
    assert_eq!(on, vec![0, 5, 6, 12]);
    assert_eq!(p.buttons.len(), 17);
    assert_eq!(p.axes[0], 0.0);
    assert_eq!(p.axes[1], -1.0);
    assert_eq!(p.axes[3], 1.0);
}

#[test]
fn a_zona_morta_configurada_vale_para_as_alavancas() {
    let zone = Zone::default();
    assert_eq!(zone.get(), 0.15);
    // 20% de drift na horizontal
    let drift = || vec![xinput_pad(0, 0, 0, [6553, 0, 0, 0])];
    assert!((drift()[0].axes[0] - 0.2).abs() < 0.001);
    assert!(calm(drift(), zone.get())[0].axes[0] > 0.0);
    zone.set(0.25);
    assert_eq!(calm(drift(), zone.get())[0].axes, [0.0; 4]);
    // zero mostra a alavanca crua, para o teste de drift
    zone.set(0.0);
    assert!(calm(drift(), zone.get())[0].axes[0] > 0.0);
    // nada fora dos limites entra
    zone.set(f64::NAN);
    assert_eq!(zone.get(), 0.0);
    zone.set(7.0);
    assert_eq!(zone.get(), 0.8);
}

#[test]
fn trocar_a_zona_morta_nao_acorda_a_leitura() {
    let pads = Pads::default();
    pads.set_deadzone(0.4);
    assert_eq!(pads.threads_started(), 0);
}

#[test]
fn video_so_abre_com_id_de_video() {
    for bad in ["", "https://exemplo.com", "dQw4w9WgXc&", "-x"] {
        assert!(sf6_guia_lib::releases::open_video(bad, None).is_err(), "{bad}");
    }
}

#[test]
fn arquivo_de_combos_leva_o_nome_do_lutador() {
    use sf6_guia_lib::backup::combos_path;
    let dir = std::path::Path::new("/tmp/x");
    assert_eq!(combos_path(dir, "m-bison", |_| false), dir.join("hit-confirm-combos-m-bison.json"));
    for bad in ["../../etc/x", "", "A", "a/b", "a\\b"] {
        assert_eq!(combos_path(dir, bad, |_| false), dir.join("hit-confirm-combos.json"), "{bad}");
    }
}

#[test]
fn xinput_todos_os_botoes() {
    let bits = [
        (0x1000, 0),
        (0x2000, 1),
        (0x4000, 2),
        (0x8000, 3),
        (0x0100, 4),
        (0x0200, 5),
        (0x0020, 8),
        (0x0010, 9),
        (0x0040, 10),
        (0x0080, 11),
        (0x0001, 12),
        (0x0002, 13),
        (0x0004, 14),
        (0x0008, 15),
    ];
    for (bit, i) in bits {
        let p = xinput_pad(bit, 0, 0, [0; 4]);
        assert!(p.buttons[i], "bit {bit:#06x} -> {i}");
        assert_eq!(p.buttons.iter().filter(|b| **b).count(), 1, "bit {bit:#06x}");
    }
}

fn on(p: &Pad) -> Vec<usize> {
    p.buttons.iter().enumerate().filter(|(_, b)| **b).map(|(i, _)| i).collect()
}

/// Um relatório com as alavancas, o direcional e os botões a partir de `sticks` e `keys`.
fn report(id: u8, len: usize, sticks: usize, keys: usize, pressed: [u8; 3]) -> Vec<u8> {
    let mut r = vec![0; len];
    r[0] = id;
    r[sticks..sticks + 4].copy_from_slice(&[0, 255, 128, 128]);
    r[keys..keys + 3].copy_from_slice(&pressed);
    r
}

#[test]
fn dualsense_e_dualshock_no_mapeamento_padrao() {
    // direcional para baixo à direita, X e □; R1 e L2; botão PS
    let keys = [0x20 | 0x10 | 3, 0x02 | 0x04, 0x01];
    let cases = [
        ("DualSense no cabo", 0x0ce6, report(0x01, 64, 1, 8, keys)),
        ("DualSense por Bluetooth", 0x0ce6, report(0x31, 78, 2, 9, keys)),
        ("DualSense por Bluetooth, modo simples", 0x0df2, report(0x01, 78, 1, 5, keys)),
        ("DualShock 4 no cabo", 0x09cc, report(0x01, 64, 1, 5, keys)),
        ("DualShock 4 por Bluetooth", 0x05c4, report(0x11, 547, 3, 7, keys)),
        ("DualShock 4 por Bluetooth, modo simples", 0x05c4, report(0x01, 547, 1, 5, keys)),
    ];
    for (what, id, r) in cases {
        let p = sony_pad("x", id, &r).unwrap_or_else(|| panic!("{what}"));
        assert_eq!(on(&p), [0, 2, 5, 6, 13, 15, 16], "{what}");
        assert_eq!((p.axes[0], p.axes[1]), (-1.0, 1.0), "{what}");
        assert!(p.axes[2].abs() < 0.01, "{what}");
    }
    // 8 é o direcional solto
    let idle = sony_pad("x", 0x0ce6, &report(0x01, 64, 1, 8, [8, 0, 0])).unwrap();
    assert_eq!(on(&idle), Vec::<usize>::new());
}

#[test]
fn relatorio_estranho_nao_derruba_a_leitura() {
    for r in [&[][..], &[0x01], &[0x31, 0, 0], &[0x05; 64], &[0x11; 8]] {
        assert_eq!(sony_pad("x", 0x0ce6, r), None);
        assert_eq!(sony_pad("x", 0x09cc, r), None);
    }
}

#[test]
fn controle_directinput_generico() {
    let p = generic_pad("Arcade", &[1, 12, 13, 0, 900], Some(7), [0.0, -1.0]);
    // o 13º botão pula o direcional, que ocupa de 12 a 15
    assert_eq!(on(&p), [0, 11, 12, 14, 16]);
    assert_eq!(p.axes, [0.0, -1.0, 0.0, 0.0]);
    assert_eq!(on(&generic_pad("Arcade", &[], None, [0.0; 2])), Vec::<usize>::new());
}

#[test]
fn limites_que_o_aparelho_declara() {
    let byte = Range { min: 0, max: 255, bits: 8 };
    assert_eq!((byte.axis(0), byte.axis(255)), (-1.0, 1.0));
    // com sinal, e o máximo de 16 bits escrito como -1
    let signed = Range { min: -32768, max: 32767, bits: 16 };
    assert_eq!((signed.axis(0x8000), signed.axis(0x7fff)), (-1.0, 1.0));
    assert_eq!(Range { min: 0, max: -1, bits: 16 }.axis(65535), 1.0);
    assert_eq!(Range::default().axis(5), 0.0);
    // o direcional conta de 0 a 7, de 1 a 8 ou de 0 a 3
    assert_eq!(Range { min: 0, max: 7, bits: 4 }.hat(15), None);
    assert_eq!(Range { min: 1, max: 8, bits: 4 }.hat(1), Some(0));
    assert_eq!(Range { min: 1, max: 8, bits: 4 }.hat(0), None);
    assert_eq!(Range { min: 0, max: 3, bits: 4 }.hat(2), Some(4));
}

#[test]
fn o_mesmo_controle_tem_o_mesmo_nome_no_navegador() {
    let name = pad_name("Wireless Controller", 0x054c, 0x09cc);
    assert_eq!(name, "Wireless Controller (STANDARD GAMEPAD Vendor: 054c Product: 09cc)");
    assert_eq!(pad_name(" ", 0x0079, 0x0006), "Controle (Vendor: 0079 Product: 0006)");
    assert!(is_sony(0x054c, 0x0ce6) && !is_sony(0x054c, 0x0268) && !is_sony(0x0079, 0x0ce6));
    // esses o XInput já lê
    assert!(is_xinput(r"\\?\HID#VID_045E&PID_028E&IG_00#8&1"));
    assert!(!is_xinput(r"\\?\HID#VID_054C&PID_0CE6&MI_03#8&1"));
}

#[test]
fn ligar_e_desligar_o_controle_usa_uma_thread_so() {
    let sent: Arc<Mutex<usize>> = Arc::default();
    let mut pads = Pads::default();
    for _ in 0..5 {
        let s = sent.clone();
        pads.start(move |_| *s.lock().unwrap() += 1);
        std::thread::sleep(Duration::from_millis(20));
        pads.stop();
    }
    assert_eq!(pads.threads_started(), 1);
}

#[test]
fn le_o_progresso_salvo_pelo_electron() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/electron-localstorage");
    let before: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
    let got = sf6_guia_lib::legacy::read(&dir);
    let progress: serde_json::Value = serde_json::from_str(got.progress.as_deref().unwrap()).unwrap();
    assert_eq!(progress["learned"], serde_json::json!(["ryu-poke-com-hadoken", "ken-combo-básico"]));
    assert_eq!(progress["lastCharacter"], "e-honda");
    let bindings: serde_json::Value = serde_json::from_str(got.bindings.as_deref().unwrap()).unwrap();
    assert_eq!(bindings["HP"][0]["code"], "KeyZ");
    // ler não mexe nos arquivos do app antigo
    let after: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
    assert_eq!(before.len(), after.len());
}

#[test]
fn sem_app_antigo_nao_ha_nada_para_importar() {
    let got = sf6_guia_lib::legacy::read(std::path::Path::new("/caminho/que/nao/existe"));
    assert_eq!(got.progress, None);
    assert_eq!(got.bindings, None);
}

/// Janela de mentira que imita o Windows: maximizada, ela informa o tamanho da tela;
/// `normal` é o tamanho que volta ao desmaximizar.
struct FakeFrame {
    maximized: std::cell::Cell<bool>,
    normal: std::cell::Cell<Bounds>,
    on_top: std::cell::Cell<bool>,
    see_through: std::cell::Cell<bool>,
    overlay: std::cell::Cell<bool>,
}

impl FakeFrame {
    fn new(maximized: bool) -> Self {
        FakeFrame {
            maximized: std::cell::Cell::new(maximized),
            normal: std::cell::Cell::new(NORMAL),
            on_top: std::cell::Cell::new(false),
            see_through: std::cell::Cell::new(false),
            overlay: std::cell::Cell::new(false),
        }
    }
}

const SCREEN: Bounds = Bounds { x: -8, y: -8, width: 1936, height: 1056, maximized: true };

impl Frame for FakeFrame {
    fn bounds(&self) -> Option<Bounds> {
        Some(if self.maximized.get() { SCREEN } else { self.normal.get() })
    }
    fn maximize(&self) {
        self.maximized.set(true);
    }
    fn unmaximize(&self) {
        self.maximized.set(false);
    }
    fn set_compact_size(&self, mode: Option<Mode>) {
        if let Some((width, height)) = mode.map(Mode::size) {
            self.normal.set(Bounds { width, height, maximized: false, ..self.normal.get() });
        }
    }
    fn set_place(&self, at: Place) {
        self.normal.set(Bounds { x: at.x, y: at.y, ..self.normal.get() });
    }
    fn monitors(&self) -> (Vec<Monitor>, usize) {
        (vec![Monitor { x: 0, y: 0, width: 1920, height: 1040, scale: 1.0 }], 0)
    }
    fn set_bounds(&self, b: Bounds) {
        self.normal.set(Bounds { maximized: false, ..b });
    }
    fn set_on_top(&self, on: bool) {
        self.on_top.set(on);
    }
    fn set_see_through(&self, on: bool) {
        self.see_through.set(on);
    }
    fn set_overlay(&self, on: bool) {
        self.overlay.set(on);
    }
}

fn seen(w: &FakeFrame) -> Option<(i32, i32, u32, u32)> {
    w.bounds().map(|b| (b.x, b.y, b.width, b.height))
}

#[test]
fn compacta_a_partir_de_maximizada_volta_maximizada_e_desmaximiza_no_tamanho_de_antes() {
    let w = FakeFrame::new(true);
    let st = std::sync::Mutex::new(CompactState::default());
    toggle_compact(&st, &w, true, Mode::Train, None);
    assert!(!w.maximized.get() && w.on_top.get());
    toggle_compact(&st, &w, false, Mode::Train, None);
    assert!(w.maximized.get(), "volta maximizada");
    assert!(!w.on_top.get());
    w.unmaximize();
    assert_eq!(w.bounds(), Some(NORMAL), "desmaximizar volta ao tamanho de antes, não ao da tela");
}

#[test]
fn compacta_abre_no_pe_da_tela_ou_onde_a_pessoa_deixou_e_volta_ao_mesmo_lugar() {
    let w = FakeFrame::new(false);
    let st = std::sync::Mutex::new(CompactState::default());
    toggle_compact(&st, &w, true, Mode::Train, None);
    assert_eq!(seen(&w), Some((680, 889, 560, 110)));
    assert!(w.see_through.get() && w.overlay.get(), "sem barra de título e com o fundo por conta da interface");
    // trocar de modo não perde o tamanho normal
    toggle_compact(&st, &w, true, Mode::Fight, Some(Place { x: 30, y: 40 }));
    assert_eq!(seen(&w), Some((30, 40, 220, 36)));
    toggle_compact(&st, &w, false, Mode::Fight, None);
    assert_eq!(w.bounds(), Some(NORMAL));
    assert!(!w.see_through.get() && !w.on_top.get() && !w.overlay.get() && !w.maximized.get());
}

#[test]
fn desligar_sem_estar_compacta_nao_mexe_na_janela() {
    // cada tela recarregada desliga a janela compacta por garantia
    let w = FakeFrame::new(true);
    toggle_compact(&std::sync::Mutex::new(CompactState::default()), &w, false, Mode::Train, None);
    assert!(w.maximized.get());
}

#[test]
fn o_modo_e_o_lugar_vem_da_interface() {
    assert_eq!(serde_json::from_str::<Mode>(&format!("\"{}\"", Mode::Fight.id())).unwrap(), Mode::Fight);
    assert_eq!(serde_json::from_str::<Option<Place>>(r#"{"x":-5,"y":7}"#).unwrap(), Some(Place { x: -5, y: 7 }));
    assert_eq!(serde_json::from_str::<Option<Place>>("null").unwrap(), None);
}

#[test]
fn atalho_que_devolve_os_cliques_e_valido() {
    use std::str::FromStr;
    assert!(tauri_plugin_global_shortcut::Shortcut::from_str(sf6_guia_lib::window::RELEASE_SHORTCUT).is_ok());
}

#[test]
fn backup_ganha_nome_com_a_data_e_nao_sobrescreve() {
    use sf6_guia_lib::backup::backup_path;
    use std::path::Path;
    let dir = Path::new("/tmp/x");
    assert_eq!(backup_path(dir, "2026-12-17", |_| false), dir.join("hit-confirm-backup-2026-12-17.json"));
    let taken = [dir.join("hit-confirm-backup-2026-12-17.json"), dir.join("hit-confirm-backup-2026-12-17 (2).json")];
    assert_eq!(
        backup_path(dir, "2026-12-17", |p| taken.iter().any(|t| t == p)),
        dir.join("hit-confirm-backup-2026-12-17 (3).json")
    );
    // nada de caminho vindo da interface
    assert_eq!(backup_path(dir, "../../etc/x", |_| false), dir.join("hit-confirm-backup.json"));
}

#[test]
fn backup_grava_o_arquivo() {
    let dir = std::env::temp_dir().join(format!("hc-backup-{}", std::process::id()));
    let a = sf6_guia_lib::backup::save(&dir, "2026-12-17", "{}").unwrap();
    let b = sf6_guia_lib::backup::save(&dir, "2026-12-17", "{\"b\":1}").unwrap();
    assert_ne!(a, b);
    assert_eq!(std::fs::read_to_string(&b).unwrap(), "{\"b\":1}");
    let _ = std::fs::remove_dir_all(&dir);
}
