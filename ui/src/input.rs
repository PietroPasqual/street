//! Junta teclado e controle num fluxo único de eventos (o `useInputs` da versão anterior).
//!
//! - Teclado da janela: sempre; é por aqui que a calibração lê a tecla.
//! - Teclado global (casca desktop): só as teclas calibradas, e só quando a janela não está em foco.
//! - Controle: a API de gamepad do navegador (consulta rápida só com controle conectado) somada aos
//!   controles que a casca lê por XInput, como se fossem um só.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashSet};
use std::rc::Rc;
use std::time::Duration;

use js_sys::{Array, Function, Reflect};
use leptos::prelude::*;
use send_wrapper::SendWrapper;
use sf6_core::clock::ClockSync;
use sf6_core::input::bindings::{
    Binding, Bindings, PadSnapshot, binding_label, controls_for_key, describe_pad_change, diff_controls, key_codes,
    key_controls, merge_pads, pad_capture, pad_controls,
};
use sf6_core::input::deadzone::{DriftTest, apply_deadzone};
use sf6_core::input::types::{Control, InputEvent};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

use crate::bridge;
use crate::components::command_palette::opens_palette;

const PAD_POLL_MS: i32 = 4;
/// Sem controle conectado, só uma olhada de vez em quando (o evento gamepadconnected costuma avisar antes).
const PAD_PROBE_MS: i32 = 1000;
/// De quanto em quanto tempo o teste de drift olha a alavanca.
const DRIFT_READ_MS: u64 = 20;

/// Relógio da página (mesma base de `KeyboardEvent.timeStamp`).
pub fn now() -> f64 {
    web_sys::window().and_then(|w| w.performance()).map(|p| p.now()).unwrap_or(0.0)
}

fn has_focus() -> bool {
    web_sys::window().and_then(|w| w.document()).and_then(|d| d.has_focus().ok()).unwrap_or(true)
}

fn focused_button() -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.active_element())
        .is_some_and(|el| el.tag_name().eq_ignore_ascii_case("button"))
}

/// Num campo de escrever ou numa janela de diálogo, a tecla é texto ou comando da janela, não golpe.
fn writing(target: Option<web_sys::EventTarget>) -> bool {
    const FIELDS: &str = "textarea, input[type='search'], input[type='text'], [contenteditable], dialog[open]";
    let Some(el) = target.and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return false };
    el.closest(FIELDS).ok().flatten().is_some()
}

fn is_button_key(code: &str) -> bool {
    matches!(code, "Space" | "Enter" | "NumpadEnter")
}

fn num(v: &JsValue, key: &str) -> Option<f64> {
    Reflect::get(v, &key.into()).ok()?.as_f64()
}

/// Controles conectados no navegador, lidos sem `instanceof` (funciona com qualquer objeto parecido).
fn browser_pads() -> Vec<(String, PadSnapshot)> {
    let Some(nav) = web_sys::window().map(|w| w.navigator()) else { return vec![] };
    let Some(f) = Reflect::get(&nav, &"getGamepads".into()).ok().and_then(|f| f.dyn_into::<Function>().ok()) else {
        return vec![];
    };
    let Ok(list) = f.call0(&nav) else { return vec![] };
    if list.is_null() || list.is_undefined() {
        return vec![];
    }
    Array::from(&list)
        .iter()
        .filter(|p| p.is_object() && Reflect::get(p, &"connected".into()).ok().and_then(|c| c.as_bool()) == Some(true))
        .map(|p| {
            let id = Reflect::get(&p, &"id".into()).ok().and_then(|v| v.as_string()).unwrap_or_default();
            let buttons = Reflect::get(&p, &"buttons".into())
                .map(|b| {
                    Array::from(&b)
                        .iter()
                        .map(|x| Reflect::get(&x, &"pressed".into()).ok().and_then(|v| v.as_bool()).unwrap_or(false))
                        .collect()
                })
                .unwrap_or_default();
            let axes = Reflect::get(&p, &"axes".into())
                .map(|a| Array::from(&a).iter().map(|x| x.as_f64().unwrap_or(0.0)).collect())
                .unwrap_or_default();
            (id, PadSnapshot { buttons, axes })
        })
        .collect()
}

/// A zona morta em uso e o teste de drift, que lê a alavanca sem ela.
#[derive(Clone, Copy)]
pub struct Sticks {
    pub zone: RwSignal<f64>,
    pub testing: RwSignal<bool>,
    /// As medidas do teste; `None` fora dele.
    pub drift: StoredValue<Option<DriftTest>>,
}

impl Sticks {
    fn zone_now(self) -> f64 {
        if self.testing.get() { 0.0 } else { self.zone.get() }
    }
}

#[derive(Default)]
struct PadState {
    prev_controls: BTreeSet<Control>,
    prev_snap: Option<PadSnapshot>,
    prev_name: Option<String>,
    fast: Option<i32>,
    slow: Option<i32>,
    /// O último retrato que a casca mandou (XInput).
    bridge: Vec<(String, PadSnapshot)>,
}

struct Inner {
    bindings: RwSignal<Bindings>,
    calibrating: RwSignal<Option<Control>>,
    sticks: Sticks,
    on_event: Rc<dyn Fn(InputEvent)>,
    on_capture: Rc<dyn Fn(Option<Binding>)>,
    global: RwSignal<bool>,
    pad_name: RwSignal<Option<String>>,
    raw: RwSignal<Option<String>>,
    /// Teclas seguradas, venham da janela ou do leitor global: evita evento duplicado e tecla presa.
    held: RefCell<HashSet<String>>,
    /// Foco trazido pelo Tab (e não por clique)? O `:focus-visible` não serve: o Chromium o liga em qualquer tecla.
    tabbed: Cell<bool>,
    pads: RefCell<PadState>,
    read_fn: RefCell<Option<Function>>,
    probe_fn: RefCell<Option<Function>>,
    /// A diferença entre o relógio da casca e o da página.
    clock: Cell<ClockSync>,
}

impl Inner {
    /// A hora de um aviso da casca (`at`) no relógio da página.
    fn bridge_time(&self, payload: &JsValue) -> f64 {
        let arrival = now();
        let Some(at) = num(payload, "at") else { return arrival };
        let mut clock = self.clock.get();
        let t = clock.convert(at, arrival);
        self.clock.set(clock);
        t
    }

    fn capturing(&self) -> bool {
        self.calibrating.with_untracked(Option::is_some)
    }

    /// Muda as teclas seguradas e avisa só os controles que mudaram de estado com isso.
    fn change_held(&self, t: f64, change: impl FnOnce(&mut HashSet<String>)) {
        let controls = || self.bindings.with_untracked(|b| key_controls(self.held.borrow().iter(), b));
        let before = controls();
        change(&mut self.held.borrow_mut());
        for e in diff_controls(&before, &controls(), t) {
            (self.on_event)(e);
        }
    }

    fn key_down(&self, code: &str, t: f64) {
        self.change_held(t, |held| {
            held.insert(code.to_owned());
        });
    }

    fn key_up(&self, code: &str, t: f64) {
        self.change_held(t, |held| {
            held.remove(code);
        });
    }

    fn release_all(&self) {
        self.change_held(now(), HashSet::clear);
    }

    /// Ctrl+K é da busca do app, a não ser que o Ctrl esteja calibrado: aí ele e o K são golpes.
    fn for_palette(&self, e: &web_sys::KeyboardEvent) -> bool {
        let modifier = if e.ctrl_key() { ["ControlLeft", "ControlRight"] } else { ["MetaLeft", "MetaRight"] };
        opens_palette(e)
            && self.bindings.with_untracked(|b| modifier.iter().all(|code| controls_for_key(code, b).is_empty()))
    }

    fn on_key_down(&self, e: &web_sys::KeyboardEvent) {
        if e.key() == "Tab" {
            self.tabbed.set(true);
        }
        if writing(e.target()) {
            return;
        }
        let code = e.code();
        if !e.repeat() {
            self.raw.set(Some(format!("Teclado — {}", binding_label(&Binding::Key { code: code.clone() }))));
        }
        if self.capturing() {
            e.prevent_default();
            e.stop_propagation();
            if !e.repeat() {
                (self.on_capture)(if code == "Escape" { None } else { Some(Binding::Key { code }) });
            }
            return;
        }
        if self.for_palette(e) || self.bindings.with_untracked(|b| controls_for_key(&code, b).is_empty()) {
            return;
        }
        // Espaço/Enter num botão focado pelo teclado (Tab): aperta o botão. Com foco de clique, continua tecla do jogo.
        if !self.held.borrow().contains(&code) && is_button_key(&code) && self.tabbed.get() && focused_button() {
            return;
        }
        // tecla de jogo: não deixa o Espaço apertar botões nem as letras mexerem em listas
        e.prevent_default();
        let t = e.time_stamp();
        self.key_down(&code, if t > 0.0 { t } else { now() });
    }

    fn on_key_up(&self, e: &web_sys::KeyboardEvent) {
        let code = e.code();
        if self.bindings.with_untracked(|b| controls_for_key(&code, b).is_empty()) {
            return;
        }
        // não virou tecla do jogo ao descer (apertou um botão focado): o navegador termina o clique
        if !self.held.borrow().contains(&code) {
            return;
        }
        e.prevent_default();
        let t = e.time_stamp();
        self.key_up(&code, if t > 0.0 { t } else { now() });
    }

    /// Tecla vinda do leitor global da casca. Com a janela em foco, quem lê é a própria janela.
    fn on_global_key(&self, payload: &JsValue) {
        if has_focus() {
            return;
        }
        let Some(code) = Reflect::get(payload, &"code".into()).ok().and_then(|v| v.as_string()) else { return };
        let down = Reflect::get(payload, &"down".into()).ok().and_then(|v| v.as_bool()).unwrap_or(false);
        let t = self.bridge_time(payload);
        if down {
            self.raw.set(Some(format!(
                "Teclado, com o jogo em foco — {}",
                binding_label(&Binding::Key { code: code.clone() })
            )));
        }
        if !down {
            self.key_up(&code, t);
        } else if !self.capturing() {
            self.key_down(&code, t);
        }
    }

    fn on_bridge_pads(&self, payload: &JsValue) {
        let Ok(list) = Reflect::get(payload, &"pads".into()) else { return };
        if list.is_null() || list.is_undefined() {
            return;
        }
        let pads = Array::from(&list)
            .iter()
            .filter(JsValue::is_object)
            .map(|p| {
                let name = Reflect::get(&p, &"name".into()).ok().and_then(|v| v.as_string()).unwrap_or_default();
                let buttons = Reflect::get(&p, &"buttons".into())
                    .map(|b| Array::from(&b).iter().map(|x| x.as_bool().unwrap_or(false)).collect())
                    .unwrap_or_default();
                let axes = Reflect::get(&p, &"axes".into())
                    .map(|a| Array::from(&a).iter().map(|x| x.as_f64().unwrap_or(0.0)).collect())
                    .unwrap_or_default();
                (name, PadSnapshot { buttons, axes })
            })
            .collect();
        let t = self.bridge_time(payload);
        self.pads.borrow_mut().bridge = pads;
        self.read_at(t);
    }

    fn set_interval(f: &Option<Function>, ms: i32) -> Option<i32> {
        let f = f.as_ref()?;
        web_sys::window()?.set_interval_with_callback_and_timeout_and_arguments_0(f, ms).ok()
    }

    fn clear_interval(id: Option<i32>) {
        if let (Some(id), Some(w)) = (id, web_sys::window()) {
            w.clear_interval_with_handle(id);
        }
    }

    fn start_slow(&self) {
        let mut p = self.pads.borrow_mut();
        Self::clear_interval(p.fast.take());
        if p.slow.is_none() {
            p.slow = Self::set_interval(&self.probe_fn.borrow(), PAD_PROBE_MS);
        }
    }

    fn start_fast(&self) {
        let mut p = self.pads.borrow_mut();
        Self::clear_interval(p.slow.take());
        if p.fast.is_none() {
            p.fast = Self::set_interval(&self.read_fn.borrow(), PAD_POLL_MS);
        }
    }

    fn read(&self) {
        self.read_at(now());
    }

    /// Os controles que só o navegador vê. O mesmo aparelho lido também pela casca chegaria duas vezes, uma atrasada:
    /// o botão já solto numa leitura continuaria apertado na outra.
    fn browser_only(&self) -> Vec<(String, PadSnapshot)> {
        let mut pads = browser_pads();
        let shell = &self.pads.borrow().bridge;
        pads.retain(|(name, _)| shell.iter().all(|(own, _)| own != name));
        pads
    }

    fn read_at(&self, t: f64) {
        let browser = self.browser_only();
        let browser_empty = browser.is_empty();
        let capturing = self.capturing();
        let (name_changed, events, captured, seen) = {
            let mut st = self.pads.borrow_mut();
            let all: Vec<&(String, PadSnapshot)> = browser.iter().chain(st.bridge.iter()).collect();
            let mut names: Vec<&str> = Vec::new();
            for (n, _) in &all {
                if !names.contains(&n.as_str()) {
                    names.push(n);
                }
            }
            let name = (!names.is_empty()).then(|| names.join(" + "));
            let mut snaps: Vec<PadSnapshot> = all.iter().map(|(_, s)| s.clone()).collect();
            self.sticks.drift.update_value(|test| {
                if let Some(test) = test {
                    snaps.iter().for_each(|s| test.add(&s.axes));
                }
            });
            // a da casca já chega assim; a do navegador vem crua
            let zone = self.sticks.zone.get_untracked();
            snaps.iter_mut().for_each(|s| apply_deadzone(&mut s.axes, zone));
            let snap = merge_pads(&snaps);
            // para o monitor da calibração: o que acabou de mudar, e em qual aparelho
            let seen = snap
                .as_ref()
                .and_then(|s| describe_pad_change(st.prev_snap.as_ref(), s))
                .map(|what| format!("{} — {what}", name.as_deref().unwrap_or("Controle")));
            let next = self.bindings.with_untracked(|b| pad_controls(snap.as_ref(), b));
            let events = diff_controls(&st.prev_controls, &next, t);
            let name_changed = if name != st.prev_name {
                st.prev_name = name.clone();
                Some(name)
            } else {
                None
            };
            if capturing {
                // calibrando: o novo botão vai para a calibração, mas soltar o que estava apertado ainda conta
                let b = pad_capture(st.prev_snap.as_ref(), snap.as_ref());
                st.prev_snap = snap;
                st.prev_controls = st.prev_controls.intersection(&next).copied().collect();
                (name_changed, events.into_iter().filter(|e| !e.down).collect::<Vec<_>>(), b, seen)
            } else {
                st.prev_snap = snap;
                st.prev_controls = next;
                (name_changed, events, None, seen)
            }
        };
        if seen.is_some() {
            self.raw.set(seen);
        }
        if let Some(n) = name_changed {
            self.pad_name.set(n);
        }
        for e in events {
            (self.on_event)(e);
        }
        if let Some(b) = captured {
            (self.on_capture)(Some(b));
        }
        // o último controle do navegador saiu (o que estava apertado já foi solto acima): volta a ficar parado
        if browser_empty {
            self.start_slow();
        }
    }

    fn probe(&self) {
        if !self.browser_only().is_empty() {
            self.start_fast();
            self.read();
        }
    }
}

/// O que a tela mostra sobre as fontes de entrada.
#[derive(Clone, Copy)]
pub struct Inputs {
    /// O teclado está vindo do leitor global (qualquer janela)?
    pub global: RwSignal<bool>,
    /// Nome dos controles conectados, se houver.
    pub pad: RwSignal<Option<String>>,
    /// A última tecla ou botão recebido, em palavras (monitor da calibração), mesmo os sem uso no Treino.
    pub raw: RwSignal<Option<String>>,
}

type Handler = Box<dyn Fn(&Inner, web_sys::Event)>;
type Listeners = Vec<(&'static str, bool, Closure<dyn FnMut(web_sys::Event)>)>;

/// Liga teclado e controles enquanto o componente que chamou estiver montado.
pub fn use_inputs(
    bindings: RwSignal<Bindings>,
    calibrating: RwSignal<Option<Control>>,
    sticks: Sticks,
    on_event: Rc<dyn Fn(InputEvent)>,
    on_capture: Rc<dyn Fn(Option<Binding>)>,
) -> Inputs {
    let out = Inputs { global: RwSignal::new(false), pad: RwSignal::new(None), raw: RwSignal::new(None) };
    let inner = Rc::new(Inner {
        bindings,
        calibrating,
        sticks,
        on_event,
        on_capture,
        global: out.global,
        pad_name: out.pad,
        raw: out.raw,
        held: RefCell::default(),
        tabbed: Cell::new(false),
        pads: RefCell::default(),
        read_fn: RefCell::default(),
        probe_fn: RefCell::default(),
        clock: Cell::default(),
    });

    // intervalos do controle
    let read_cb = {
        let i = inner.clone();
        Closure::<dyn FnMut()>::new(move || i.read())
    };
    let probe_cb = {
        let i = inner.clone();
        Closure::<dyn FnMut()>::new(move || i.probe())
    };
    *inner.read_fn.borrow_mut() = Some(read_cb.as_ref().unchecked_ref::<Function>().clone());
    *inner.probe_fn.borrow_mut() = Some(probe_cb.as_ref().unchecked_ref::<Function>().clone());

    // eventos da janela
    let mut listeners: Listeners = Vec::new();
    let mut on = |name: &'static str, capture: bool, f: Handler| {
        let i = inner.clone();
        listeners.push((name, capture, Closure::new(move |e: web_sys::Event| f(&i, e))));
    };
    on("pointerdown", true, Box::new(|i, _| i.tabbed.set(false)));
    on(
        "keydown",
        true,
        Box::new(|i, e| {
            if let Some(k) = e.dyn_ref::<web_sys::KeyboardEvent>() {
                i.on_key_down(k);
            }
        }),
    );
    on(
        "keyup",
        true,
        Box::new(|i, e| {
            if let Some(k) = e.dyn_ref::<web_sys::KeyboardEvent>() {
                i.on_key_up(k);
            }
        }),
    );
    // trocar de janela não pode deixar tecla "presa" (cada fonte só vê metade da história)
    on("blur", false, Box::new(|i, _| i.release_all()));
    on("focus", false, Box::new(|i, _| i.release_all()));
    on("gamepadconnected", false, Box::new(|i, _| i.probe()));
    on("gamepaddisconnected", false, Box::new(|i, _| i.read()));
    if let Some(w) = web_sys::window() {
        for (name, capture, cb) in &listeners {
            let _ = w.add_event_listener_with_callback_and_bool(name, cb.as_ref().unchecked_ref(), *capture);
        }
    }

    if browser_pads().is_empty() {
        inner.start_slow();
    } else {
        inner.start_fast();
    }

    // controles lidos pela casca (XInput), que funcionam com o jogo em foco
    let pads_listener = if bridge::available() {
        let i = inner.clone();
        let l = bridge::listen("pads", move |p| i.on_bridge_pads(&p));
        bridge::fire("pads_start", JsValue::UNDEFINED);
        l
    } else {
        None
    };

    // a casca aplica a mesma zona morta antes de mandar
    Effect::new(move |_| {
        bridge::fire("pads_set_deadzone", bridge::args(&[("value", sticks.zone_now().into())]));
    });
    // a alavanca parada não manda nada: no teste, a leitura é por relógio
    let test_reader = StoredValue::new_local(inner.clone());
    Effect::new(move |_| {
        if !sticks.testing.get() {
            return;
        }
        let read = move || {
            let _ = test_reader.try_with_value(|i| i.read());
        };
        let clock = set_interval_with_handle(read, Duration::from_millis(DRIFT_READ_MS)).ok();
        on_cleanup(move || {
            if let Some(clock) = clock {
                clock.clear();
            }
        });
    });

    // leitor global de teclado: inicia uma vez no mount; trocas de calibração só atualizam o filtro
    let codes = Memo::new(move |_| {
        let mut c = bindings.with(key_codes);
        c.sort();
        c.dedup();
        c
    });
    if bridge::available() {
        let initial_codes = codes.get_untracked();
        let inner_start = inner.clone();
        let cancelled = Rc::new(Cell::new(false));
        let slot: Rc<RefCell<Option<bridge::Listener>>> = Rc::default();
        let (c, s, i) = (cancelled.clone(), slot.clone(), inner_start);
        let global = i.global;
        wasm_bindgen_futures::spawn_local(async move {
            let arr: Array = initial_codes.iter().map(|x| JsValue::from_str(x)).collect();
            let r = bridge::invoke("keyboard_start", bridge::args(&[("codes", arr.into())])).await;
            if c.get() {
                return;
            }
            let r = r.unwrap_or(JsValue::UNDEFINED);
            i.bridge_time(&r);
            let ok = Reflect::get(&r, &"ok".into()).ok().and_then(|v| v.as_bool());
            if ok != Some(true) {
                // sem permissão ou leitor indisponível: segue com o teclado da janela
                global.set(false);
                return;
            }
            let i2 = i.clone();
            *s.borrow_mut() = bridge::listen("keyboard:key", move |p| i2.on_global_key(&p));
            global.set(true);
        });
        let w = SendWrapper::new((cancelled, slot));
        on_cleanup(move || {
            let (c, s) = w.take();
            c.set(true);
            s.borrow_mut().take();
            global.set(false);
            bridge::fire("keyboard_stop", JsValue::UNDEFINED);
        });
        Effect::new(move |first: Option<()>| {
            let next = codes.get();
            if first.is_some() {
                let arr: Array = next.iter().map(|x| JsValue::from_str(x)).collect();
                bridge::fire("keyboard_set_codes", bridge::args(&[("codes", arr.into())]));
            }
        });
    }

    let keep = SendWrapper::new((inner, read_cb, probe_cb, listeners, pads_listener));
    on_cleanup(move || {
        let (inner, read_cb, probe_cb, listeners, pads_listener) = keep.take();
        if let Some(w) = web_sys::window() {
            for (name, capture, cb) in &listeners {
                let _ = w.remove_event_listener_with_callback_and_bool(name, cb.as_ref().unchecked_ref(), *capture);
            }
        }
        {
            let mut p = inner.pads.borrow_mut();
            Inner::clear_interval(p.fast.take());
            Inner::clear_interval(p.slow.take());
        }
        inner.read_fn.borrow_mut().take();
        inner.probe_fn.borrow_mut().take();
        if pads_listener.is_some() {
            drop(pads_listener);
            bridge::fire("pads_stop", JsValue::UNDEFINED);
        }
        drop((read_cb, probe_cb, listeners));
    });

    out
}
