use leptos::html::{Dialog, Input};
use leptos::prelude::*;
use sf6_core::backup::{Backup, backup_keys, make_backup, read_backup};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

use crate::{bridge, storage};

/// Hora de agora em ISO (UTC) e só a data, para o nome do arquivo.
fn now_iso() -> String {
    js_sys::Date::new_0().to_iso_string().as_string().unwrap_or_default()
}

/// No navegador: baixa o texto como arquivo.
pub fn download(name: &str, text: &str) -> Option<()> {
    let parts = js_sys::Array::of1(&JsValue::from_str(text));
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type("application/json");
    let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &opts).ok()?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).ok()?;
    let a: web_sys::HtmlAnchorElement = document().create_element("a").ok()?.dyn_into().ok()?;
    a.set_href(&url);
    a.set_download(name);
    a.click();
    let _ = web_sys::Url::revoke_object_url(&url);
    Some(())
}

#[derive(Clone, PartialEq)]
enum Status {
    Idle,
    Ok(String),
    Error(String),
}

/// Exportar e importar um backup do app (progresso dos jogos, calibração e preferências).
/// Abre como diálogo a partir do link "Backup" do menu.
#[component]
pub fn BackupDialog() -> impl IntoView {
    let dialog = NodeRef::<Dialog>::new();
    let file = NodeRef::<Input>::new();
    let status = RwSignal::new(Status::Idle);
    let pending = RwSignal::new(None::<Backup>);

    let open = move |_| {
        status.set(Status::Idle);
        pending.set(None);
        if let Some(d) = dialog.get_untracked() {
            let _ = d.show_modal();
        }
    };
    let close = move |_| {
        if let Some(d) = dialog.get_untracked() {
            d.close();
        }
    };

    let export = move |_| {
        let now = now_iso();
        let values: Vec<(&str, Option<String>)> = backup_keys().into_iter().map(|k| (k, storage::get(k))).collect();
        let text = make_backup(&values, &now);
        let date = now.get(..10).unwrap_or_default().to_owned();
        if bridge::available() {
            wasm_bindgen_futures::spawn_local(async move {
                let args = bridge::args(&[("date", date.as_str().into()), ("contents", text.as_str().into())]);
                status.set(match bridge::invoke("save_backup", args).await {
                    Ok(path) => Status::Ok(format!("Backup salvo em {}.", path.as_string().unwrap_or_default())),
                    Err(e) => Status::Error(format!(
                        "Não deu para salvar o backup{}.",
                        e.as_string().map(|m| format!(": {m}")).unwrap_or_default()
                    )),
                });
            });
        } else {
            let name = format!("hit-confirm-backup-{date}.json");
            status.set(match download(&name, &text) {
                Some(()) => Status::Ok(format!("Backup baixado: {name}.")),
                None => Status::Error("Não deu para baixar o backup.".into()),
            });
        }
    };

    let pick = move |_| {
        pending.set(None);
        let Some(f) = file.get_untracked().and_then(|i| i.files()).and_then(|l| l.get(0)) else { return };
        let promise = f.text();
        wasm_bindgen_futures::spawn_local(async move {
            let text = JsFuture::from(promise).await.ok().and_then(|v| v.as_string()).unwrap_or_default();
            match read_backup(&text) {
                Ok(b) => {
                    status.set(Status::Idle);
                    pending.set(Some(b));
                }
                Err(e) => status.set(Status::Error(e)),
            }
            // escolher o mesmo arquivo de novo também dispara
            if let Some(i) = file.get_untracked() {
                i.set_value("");
            }
        });
    };

    let confirm = move |_| {
        let Some(b) = pending.get_untracked() else { return };
        for (key, value) in &b.entries {
            if !storage::try_set(key, value) {
                status.set(Status::Error(
                    "Não foi possível salvar os dados neste navegador (armazenamento cheio ou bloqueado).".into(),
                ));
                return;
            }
        }
        // o app relê tudo do zero, como ao abrir
        let _ = window().location().reload();
    };

    view! {
        <button type="button" class="link" on:click=open>"Backup"</button>
        <dialog class="backup" node_ref=dialog aria-labelledby="backup-title">
            <h2 id="backup-title">"Backup"</h2>
            <p class="backup__lede">
                "O Hit Confirm guarda tudo só neste computador. O backup junta num arquivo o jogo escolhido, o progresso de cada jogo, o histórico de treino, os seus combos, as fichas de matchup e a calibração, para levar a outro PC ou guardar antes de formatar."
            </p>
            <div class="backup__row">
                <button type="button" class="btn btn--primary btn--small" on:click=export>"Exportar backup"</button>
                <label class="btn btn--secondary btn--small backup__file">
                    "Importar backup"
                    <input type="file" accept=".json,application/json" node_ref=file on:change=pick />
                </label>
            </div>
            {move || match status.get() {
                Status::Idle => ().into_any(),
                Status::Ok(m) => view! { <p class="backup__status" role="status">{m}</p> }.into_any(),
                Status::Error(m) => view! { <p class="backup__status backup__status--error" role="alert">{m}</p> }.into_any(),
            }}
            {move || {
                pending
                    .get()
                    .map(|b| {
                        let when = b
                            .exported_at
                            .as_deref()
                            .filter(|d| d.is_ascii() && d.len() >= 10)
                            .map(|d| format!(" de {}/{}/{}", &d[8..10], &d[5..7], &d[..4]))
                            .unwrap_or_default();
                        view! {
                            <div class="backup__confirm">
                                <p>
                                    <strong>{format!("Importar o backup{when}?")}</strong>
                                    " Isto substitui, neste computador:"
                                </p>
                                <ul>{b.summary().into_iter().map(|l| view! { <li>{l}</li> }).collect_view()}</ul>
                                <div class="backup__row">
                                    <button type="button" class="btn btn--primary btn--small" on:click=confirm>
                                        "Importar e substituir"
                                    </button>
                                    <button type="button" class="link" on:click=move |_| pending.set(None)>"Cancelar"</button>
                                </div>
                            </div>
                        }
                    })
            }}
            <button type="button" class="link backup__close" on:click=close>"Fechar"</button>
        </dialog>
    }
}
