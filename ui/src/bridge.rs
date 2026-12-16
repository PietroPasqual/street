//! Ponte com a casca desktop (Tauri). No navegador ela não existe e tudo aqui vira "não disponível".
//!
//! A casca expõe `window.__TAURI__` (withGlobalTauri): `core.invoke(cmd, args)` e `event.listen(nome, cb)`.
//! Tudo é lido por `Reflect`, sem depender de tipos gerados.

use std::cell::Cell;
use std::rc::Rc;

use js_sys::{Function, Promise, Reflect};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

fn tauri() -> Option<JsValue> {
    let w = web_sys::window()?;
    let t = Reflect::get(&w, &"__TAURI__".into()).ok()?;
    (t.is_object()).then_some(t)
}

fn path(root: &JsValue, keys: &[&str]) -> Option<JsValue> {
    let mut v = root.clone();
    for k in keys {
        v = Reflect::get(&v, &(*k).into()).ok()?;
        if v.is_undefined() || v.is_null() {
            return None;
        }
    }
    Some(v)
}

/// A casca desktop está presente?
pub fn available() -> bool {
    tauri().is_some()
}

/// Chama um comando da casca. `Err` se ela não existe ou o comando falhou.
pub async fn invoke(cmd: &str, args: JsValue) -> Result<JsValue, JsValue> {
    let t = tauri().ok_or(JsValue::NULL)?;
    let core = path(&t, &["core"]).ok_or(JsValue::NULL)?;
    let f: Function = path(&core, &["invoke"]).ok_or(JsValue::NULL)?.dyn_into()?;
    let p: Promise = f.call2(&core, &cmd.into(), &args)?.dyn_into()?;
    JsFuture::from(p).await
}

/// Dispara um comando e ignora a resposta.
pub fn fire(cmd: &'static str, args: JsValue) {
    if available() {
        wasm_bindgen_futures::spawn_local(async move {
            let _ = invoke(cmd, args).await;
        });
    }
}

/// Monta `{chave: valor}` para os argumentos de um comando.
pub fn args(pairs: &[(&str, JsValue)]) -> JsValue {
    let o = js_sys::Object::new();
    for (k, v) in pairs {
        let _ = Reflect::set(&o, &(*k).into(), v);
    }
    o.into()
}

type Shared<T> = Rc<std::cell::RefCell<Option<T>>>;

/// Inscrição num evento da casca; soltar para de ouvir, mesmo se a inscrição ainda não terminou.
pub struct Listener {
    cancelled: Rc<Cell<bool>>,
    unlisten: Shared<Function>,
    closure: Shared<Closure<dyn FnMut(JsValue)>>,
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.cancelled.set(true);
        if let Some(f) = self.unlisten.borrow_mut().take() {
            let _ = f.call0(&JsValue::NULL);
            self.closure.borrow_mut().take();
        }
        // senão a inscrição ainda está a caminho: quem a recebe cancela e solta o closure
    }
}

/// Ouve `event`; `cb` recebe o `payload`. `None` se não há casca.
pub fn listen(event: &'static str, mut cb: impl FnMut(JsValue) + 'static) -> Option<Listener> {
    let t = tauri()?;
    let ev = path(&t, &["event"])?;
    let f: Function = path(&ev, &["listen"])?.dyn_into().ok()?;
    let closure = Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| {
        cb(Reflect::get(&e, &"payload".into()).unwrap_or(JsValue::UNDEFINED));
    });
    let p: Promise = f.call2(&ev, &event.into(), closure.as_ref()).ok()?.dyn_into().ok()?;
    let l = Listener {
        cancelled: Rc::new(Cell::new(false)),
        unlisten: Rc::new(std::cell::RefCell::new(None)),
        closure: Rc::new(std::cell::RefCell::new(Some(closure))),
    };
    let (cancelled, unlisten, closure) = (l.cancelled.clone(), l.unlisten.clone(), l.closure.clone());
    wasm_bindgen_futures::spawn_local(async move {
        let un = JsFuture::from(p).await.ok().and_then(|u| u.dyn_into::<Function>().ok());
        match un {
            Some(un) if !cancelled.get() => *unlisten.borrow_mut() = Some(un),
            Some(un) => {
                let _ = un.call0(&JsValue::NULL);
                closure.borrow_mut().take();
            }
            None => {
                closure.borrow_mut().take();
            }
        }
    });
    Some(l)
}
