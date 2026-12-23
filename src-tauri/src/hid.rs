//! DualShock 4, DualSense e controles DirectInput no Windows, que o XInput não enxerga.
//!
//! Só leitura: o app abre o aparelho em modo compartilhado e lê os relatórios que ele já manda. Nada é escrito nele,
//! não há driver e o jogo continua lendo o mesmo controle. A conversão dos relatórios fica fora do Windows, para
//! os testes rodarem em qualquer sistema.
use crate::pads::{Pad, TRIGGER_THRESHOLD};

pub const SONY: u16 = 0x054c;
const DS4: [u16; 3] = [0x05c4, 0x09cc, 0x0ba0];
const DUALSENSE: [u16; 2] = [0x0ce6, 0x0df2];
/// Do cabo, o relatório do DualSense tem este tamanho; por Bluetooth, outro.
const USB_REPORT: usize = 64;

/// 0 a 16 no mapeamento padrão; o 17 é o clique do touchpad, como no Chromium.
const SONY_BUTTONS: usize = 18;
/// Onde os botões acima do 12º de um controle genérico passam a contar: 12 a 15 são o direcional.
const AFTER_DPAD: usize = 16;
const GENERIC_BUTTONS: usize = 32;

/// O nome que o Chromium dá ao mesmo aparelho: assim a interface mostra um controle só.
pub fn pad_name(product: &str, vendor: u16, id: u16) -> String {
    let standard = if is_sony(vendor, id) { "STANDARD GAMEPAD " } else { "" };
    let product = product.trim();
    let product = if product.is_empty() { "Controle" } else { product };
    format!("{product} ({standard}Vendor: {vendor:04x} Product: {id:04x})")
}

pub fn is_sony(vendor: u16, id: u16) -> bool {
    vendor == SONY && (DS4.contains(&id) || DUALSENSE.contains(&id))
}

/// Os controles XInput também aparecem como HID, com `IG_` no caminho: esses já são lidos por XInput.
pub fn is_xinput(path: &str) -> bool {
    path.to_ascii_lowercase().contains("ig_")
}

/// Um byte de alavanca (128 no centro) entre -1 e 1; para baixo é positivo, como no navegador.
fn stick(v: u8) -> f64 {
    f64::from(v) / 127.5 - 1.0
}

/// As direções do direcional (0 = cima, no sentido do relógio) nos botões 12 a 15; fora de 0..8 está solto.
fn hat(buttons: &mut [bool], value: Option<u32>) {
    let on = |list: [u32; 3]| value.is_some_and(|v| list.contains(&v));
    buttons[12] = on([7, 0, 1]);
    buttons[13] = on([3, 4, 5]);
    buttons[14] = on([5, 6, 7]);
    buttons[15] = on([1, 2, 3]);
}

/// Um relatório do DualShock 4 ou do DualSense, por cabo ou Bluetooth. `None` se não é o dos botões.
pub fn sony_pad(name: &str, id: u16, report: &[u8]) -> Option<Pad> {
    let dualsense = DUALSENSE.contains(&id);
    // onde ficam as alavancas, os três bytes de botões e a força de L2 e R2
    let (sticks, keys, triggers) = match (report.first()?, dualsense) {
        (0x01, true) if report.len() == USB_REPORT => (1, 8, 5),
        (0x31, true) => (2, 9, 6),
        (0x11, false) => (3, 7, 10),
        // o modo simples do Bluetooth é igual nos dois
        (0x01, _) => (1, 5, 8),
        _ => return None,
    };
    let (sticks, keys) = (report.get(sticks..sticks + 4)?, report.get(keys..keys + 3)?);
    let mut buttons = vec![false; SONY_BUTTONS];
    const FACE: [(u8, usize); 4] = [(0x20, 0), (0x40, 1), (0x10, 2), (0x80, 3)];
    for (bit, i) in FACE {
        buttons[i] = keys[0] & bit != 0;
    }
    // L1, R1, L2, R2, Share, Options, L3 e R3, nesta ordem também no mapeamento padrão
    for bit in 0..8 {
        buttons[4 + bit] = keys[1] & (1 << bit) != 0;
    }
    // o mesmo ponto do XInput. Sem força nenhuma vale o botão: há controle de fliperama que só manda ele
    for (i, &force) in report.get(triggers..triggers + 2).into_iter().flatten().enumerate().filter(|(_, f)| **f > 0) {
        buttons[6 + i] = force > TRIGGER_THRESHOLD;
    }
    buttons[16] = keys[2] & 1 != 0;
    buttons[17] = keys[2] & 2 != 0;
    hat(&mut buttons, Some(u32::from(keys[0] & 0x0f)));
    Some(Pad { name: name.to_owned(), buttons, axes: sticks.iter().map(|&v| stick(v)).collect() })
}

/// Um valor do relatório e os limites que o aparelho declara para ele.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Range {
    pub min: i32,
    pub max: i32,
    pub bits: u16,
}

impl Range {
    /// O valor lido, com o sinal que o aparelho declara, e o máximo de verdade.
    fn real(self, raw: u32) -> (i64, i64) {
        let whole = 1i64 << self.bits.clamp(1, 32);
        let raw = i64::from(raw) & (whole - 1);
        if self.min < 0 {
            (if raw >= whole / 2 { raw - whole } else { raw }, i64::from(self.max))
        } else {
            // 65535 em 16 bits às vezes vem escrito como -1
            (raw, if self.max < self.min { whole - 1 } else { i64::from(self.max) })
        }
    }

    pub fn axis(self, raw: u32) -> f64 {
        let (v, max) = self.real(raw);
        let min = i64::from(self.min);
        if max <= min { 0.0 } else { ((v - min) as f64 / (max - min) as f64 * 2.0 - 1.0).clamp(-1.0, 1.0) }
    }

    /// A direção de 0 a 7; `None` com o direcional solto. Os de quatro direções contam de 0 a 3.
    pub fn hat(self, raw: u32) -> Option<u32> {
        let (v, max) = self.real(raw);
        let min = i64::from(self.min);
        let step = if max - min == 3 { 2 } else { 1 };
        u32::try_from(v - min).ok().filter(|_| v <= max).map(|d| d * step).filter(|&d| d < 8)
    }
}

/// Um controle DirectInput: os botões na ordem do aparelho (o 1 é o primeiro), o direcional e a alavanca.
pub fn generic_pad(name: &str, usages: &[u16], dpad: Option<u32>, stick: [f64; 2]) -> Pad {
    let mut buttons = vec![false; GENERIC_BUTTONS];
    hat(&mut buttons, dpad);
    for &usage in usages.iter().filter(|&&u| u > 0) {
        let i = usize::from(usage) - 1;
        let i = if i < 12 { i } else { i - 12 + AFTER_DPAD };
        if let Some(b) = buttons.get_mut(i) {
            *b = true;
        }
    }
    Pad { name: name.to_owned(), buttons, axes: vec![stick[0], stick[1], 0.0, 0.0] }
}

#[cfg(windows)]
pub use device::Devices;

#[cfg(windows)]
mod device {
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        CM_GET_DEVICE_INTERFACE_LIST_PRESENT, CM_Get_Device_Interface_List_SizeW, CM_Get_Device_Interface_ListW,
        CR_SUCCESS,
    };
    use windows_sys::Win32::Devices::HumanInterfaceDevice::{
        HIDD_ATTRIBUTES, HIDP_CAPS, HIDP_STATUS_SUCCESS, HIDP_VALUE_CAPS, HidD_FreePreparsedData, HidD_GetAttributes,
        HidD_GetHidGuid, HidD_GetPreparsedData, HidD_GetProductString, HidP_GetCaps, HidP_GetUsageValue,
        HidP_GetUsages, HidP_GetValueCaps, HidP_Input, PHIDP_PREPARSED_DATA,
    };
    use windows_sys::Win32::Foundation::{
        CloseHandle, ERROR_IO_INCOMPLETE, ERROR_IO_PENDING, GENERIC_READ, GetLastError, HANDLE, INVALID_HANDLE_VALUE,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_FLAG_OVERLAPPED, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING, ReadFile,
    };
    use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
    use windows_sys::core::GUID;

    use super::{Range, generic_pad, is_sony, is_xinput, pad_name, sony_pad};
    use crate::pads::Pad;

    const DESKTOP_PAGE: u16 = 0x01;
    const BUTTON_PAGE: u16 = 0x09;
    const JOYSTICK: u16 = 0x04;
    const GAMEPAD: u16 = 0x05;
    const X: u16 = 0x30;
    const Y: u16 = 0x31;
    const HAT: u16 = 0x39;
    /// Relatórios lidos de uma vez, no máximo: um controle de 1000 Hz manda 4 por volta.
    const PER_TURN: usize = 64;

    /// Um handle que se fecha sozinho.
    struct Handle(HANDLE);

    impl Handle {
        /// `access` 0 só consulta o aparelho. O compartilhamento é total: o jogo segue lendo o mesmo controle.
        fn open(path: &str, access: u32, flags: u32) -> Option<Handle> {
            let wide: Vec<u16> = path.encode_utf16().chain([0]).collect();
            let share = FILE_SHARE_READ | FILE_SHARE_WRITE;
            // SAFETY: `wide` termina em zero e vive até o fim da chamada
            let h = unsafe { CreateFileW(wide.as_ptr(), access, share, null(), OPEN_EXISTING, flags, null_mut()) };
            (h != INVALID_HANDLE_VALUE).then_some(Handle(h))
        }
    }

    impl Drop for Handle {
        fn drop(&mut self) {
            // SAFETY: o handle é nosso e só é fechado aqui
            unsafe { CloseHandle(self.0) };
        }
    }

    /// A descrição dos relatórios de um aparelho, na memória do Windows.
    struct Layout(PHIDP_PREPARSED_DATA);

    impl Drop for Layout {
        fn drop(&mut self) {
            // SAFETY: veio de `HidD_GetPreparsedData` e só é solto aqui
            unsafe { HidD_FreePreparsedData(self.0) };
        }
    }

    /// Um controle aberto, com uma leitura sempre em andamento.
    struct Device {
        path: String,
        name: String,
        sony: Option<u16>,
        layout: Layout,
        axes: [Option<Range>; 2],
        hat: Option<Range>,
        /// O Windows escreve nestes dois enquanto a leitura não termina: ficam fixos na memória.
        report: Box<[u8]>,
        wait: Box<OVERLAPPED>,
        pending: bool,
        last: Option<Pad>,
        handle: Handle,
    }

    enum Found {
        Ready(Box<Device>),
        /// Não é um controle, ou é um que o XInput já lê.
        Other,
        /// Outro programa o tem só para si: tenta de novo depois.
        Busy,
    }

    impl Device {
        fn open(path: &str) -> Found {
            let Some(info) = Handle::open(path, 0, 0) else { return Found::Other };
            let mut data: PHIDP_PREPARSED_DATA = 0;
            // SAFETY: handle válido; o Windows aloca a descrição, que `Layout` solta
            if !unsafe { HidD_GetPreparsedData(info.0, &mut data) } {
                return Found::Other;
            }
            let layout = Layout(data);
            let mut caps = HIDP_CAPS::default();
            // SAFETY: a descrição acabou de ser criada e `caps` é nosso
            let known = unsafe { HidP_GetCaps(layout.0, &mut caps) } == HIDP_STATUS_SUCCESS;
            let is_pad = caps.UsagePage == DESKTOP_PAGE && matches!(caps.Usage, JOYSTICK | GAMEPAD);
            if !known || !is_pad || caps.InputReportByteLength == 0 {
                return Found::Other;
            }
            let mut ids = HIDD_ATTRIBUTES { Size: size_of::<HIDD_ATTRIBUTES>() as u32, ..Default::default() };
            let mut product = [0u16; 127];
            // SAFETY: os dois destinos são nossos e o tamanho informado é o deles, em bytes
            unsafe {
                HidD_GetAttributes(info.0, &mut ids);
                HidD_GetProductString(info.0, product.as_mut_ptr().cast(), size_of_val(&product) as u32);
            }
            let end = product.iter().position(|&c| c == 0).unwrap_or(product.len());
            let product = String::from_utf16_lossy(&product[..end]);
            let Some(handle) = Handle::open(path, GENERIC_READ, FILE_FLAG_OVERLAPPED) else { return Found::Busy };
            let ranges = Self::ranges(&layout, caps.NumberInputValueCaps);
            let range = |usage: u16| ranges.iter().find(|(own, _)| *own == usage).map(|(_, r)| *r);
            Found::Ready(Box::new(Device {
                path: path.to_owned(),
                name: pad_name(&product, ids.VendorID, ids.ProductID),
                sony: is_sony(ids.VendorID, ids.ProductID).then_some(ids.ProductID),
                axes: [range(X), range(Y)],
                hat: range(HAT),
                layout,
                report: vec![0; usize::from(caps.InputReportByteLength)].into_boxed_slice(),
                wait: Box::default(),
                pending: false,
                last: None,
                handle,
            }))
        }

        /// Os limites de cada eixo que o aparelho declara.
        fn ranges(layout: &Layout, count: u16) -> Vec<(u16, Range)> {
            let mut list = vec![HIDP_VALUE_CAPS::default(); usize::from(count)];
            let mut len = count;
            // SAFETY: `list` tem `len` posições
            let read = unsafe { HidP_GetValueCaps(HidP_Input, list.as_mut_ptr(), &mut len, layout.0) };
            if count == 0 || read != HIDP_STATUS_SUCCESS {
                return vec![];
            }
            list.truncate(usize::from(len));
            let mut out = Vec::new();
            for caps in list.iter().filter(|c| c.UsagePage == DESKTOP_PAGE) {
                // SAFETY: `IsRange` diz qual dos dois lados da união vale; ambos são números simples
                let (first, last) = unsafe {
                    if caps.IsRange {
                        (caps.Anonymous.Range.UsageMin, caps.Anonymous.Range.UsageMax)
                    } else {
                        (caps.Anonymous.NotRange.Usage, caps.Anonymous.NotRange.Usage)
                    }
                };
                let range = Range { min: caps.LogicalMin, max: caps.LogicalMax, bits: caps.BitSize };
                out.extend([X, Y, HAT].into_iter().filter(|u| (first..=last).contains(u)).map(|u| (u, range)));
            }
            out
        }

        fn value(&self, usage: u16) -> Option<u32> {
            let mut raw = 0;
            let (report, len) = (self.report.as_ptr(), self.report.len() as u32);
            // SAFETY: o relatório tem `len` bytes e a descrição é a do mesmo aparelho
            let read =
                unsafe { HidP_GetUsageValue(HidP_Input, DESKTOP_PAGE, 0, usage, &mut raw, self.layout.0, report, len) };
            (read == HIDP_STATUS_SUCCESS).then_some(raw)
        }

        fn parse(&mut self, len: usize) -> Option<Pad> {
            if let Some(id) = self.sony {
                return sony_pad(&self.name, id, &self.report[..len]);
            }
            let mut usages = [0u16; 128];
            let mut count = usages.len() as u32;
            let (report, size) = (self.report.as_mut_ptr(), self.report.len() as u32);
            // SAFETY: `usages` tem `count` posições; o relatório tem `size` bytes
            let read = unsafe {
                HidP_GetUsages(HidP_Input, BUTTON_PAGE, 0, usages.as_mut_ptr(), &mut count, self.layout.0, report, size)
            };
            // relatório de outro assunto (bateria, movimento): o retrato anterior continua valendo
            if read != HIDP_STATUS_SUCCESS {
                return None;
            }
            let hat = self.hat.and_then(|r| r.hat(self.value(HAT)?));
            let axis = |i: usize, usage: u16| self.axes[i].and_then(|r| Some(r.axis(self.value(usage)?)));
            let stick = [axis(0, X).unwrap_or(0.0), axis(1, Y).unwrap_or(0.0)];
            Some(generic_pad(&self.name, &usages[..count as usize], hat, stick))
        }

        /// Lê o que já chegou, sem esperar. `false`: o controle foi desligado.
        fn read(&mut self) -> bool {
            for _ in 0..PER_TURN {
                if !self.pending {
                    *self.wait = OVERLAPPED::default();
                    let (buffer, size) = (self.report.as_mut_ptr(), self.report.len() as u32);
                    // SAFETY: `report` e `wait` são fixos na memória e o `Drop` espera a leitura acabar
                    let done = unsafe { ReadFile(self.handle.0, buffer, size, null_mut(), &mut *self.wait) } != 0;
                    if !done && unsafe { GetLastError() } != ERROR_IO_PENDING {
                        return false;
                    }
                    self.pending = true;
                }
                let mut len = 0;
                // SAFETY: a leitura em `wait` é a que está em andamento; sem esperar por ela
                if unsafe { GetOverlappedResult(self.handle.0, &*self.wait, &mut len, 0) } == 0 {
                    return unsafe { GetLastError() } == ERROR_IO_INCOMPLETE;
                }
                self.pending = false;
                let len = (len as usize).min(self.report.len());
                // o resto é do relatório anterior
                self.report[len..].fill(0);
                if let Some(pad) = self.parse(len) {
                    self.last = Some(pad);
                }
            }
            true
        }
    }

    impl Drop for Device {
        fn drop(&mut self) {
            if self.pending {
                let mut len = 0;
                // SAFETY: cancela a leitura em andamento e espera o Windows largar os dois buffers
                unsafe {
                    CancelIoEx(self.handle.0, &*self.wait);
                    GetOverlappedResult(self.handle.0, &*self.wait, &mut len, 1);
                }
            }
        }
    }

    /// Os caminhos de todos os aparelhos HID ligados; `None` se o Windows não soube responder agora.
    fn paths() -> Option<Vec<String>> {
        let mut guid = GUID::from_u128(0);
        let mut len = 0;
        // SAFETY: os destinos são nossos; a lista vem com o tamanho pedido logo antes
        unsafe {
            HidD_GetHidGuid(&mut guid);
            let flags = CM_GET_DEVICE_INTERFACE_LIST_PRESENT;
            if CM_Get_Device_Interface_List_SizeW(&mut len, &guid, null(), flags) != CR_SUCCESS {
                return None;
            }
            let mut list = vec![0u16; len as usize];
            // um aparelho pode ter chegado entre as duas chamadas: fica para a próxima volta
            if CM_Get_Device_Interface_ListW(&guid, null(), list.as_mut_ptr(), len, flags) != CR_SUCCESS {
                return None;
            }
            Some(list.split(|&c| c == 0).filter(|p| !p.is_empty()).map(String::from_utf16_lossy).collect())
        }
    }

    /// Os controles HID abertos. Soltar esta lista fecha todos.
    #[derive(Default)]
    pub struct Devices {
        open: Vec<Device>,
        /// O que já se sabe que não é controle: não é aberto de novo a cada busca.
        others: Vec<String>,
    }

    impl Devices {
        /// Procura controles que chegaram.
        pub fn probe(&mut self) {
            let Some(present) = paths() else { return };
            self.others.retain(|p| present.contains(p));
            for path in present {
                if self.others.contains(&path) || self.open.iter().any(|d| d.path == path) {
                    continue;
                }
                match if is_xinput(&path) { Found::Other } else { Device::open(&path) } {
                    Found::Ready(device) => self.open.push(*device),
                    Found::Other => self.others.push(path),
                    Found::Busy => {}
                }
            }
        }

        /// O retrato de agora de cada um; os que foram desligados saem da lista.
        pub fn read(&mut self) -> Vec<Pad> {
            self.open.retain_mut(Device::read);
            self.open.iter().filter_map(|d| d.last.clone()).collect()
        }
    }
}
