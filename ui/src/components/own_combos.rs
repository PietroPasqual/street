//! "Meus combos", na página do lutador: escrever, mudar, apagar, exportar e importar.
use leptos::ev::SubmitEvent;
use leptos::html::{Button, Input};
use leptos::prelude::*;
use sf6_core::data::{Character, Combo, content_for, difficulty_label};
use sf6_core::filters::by_difficulty;
use sf6_core::games::Game;
use sf6_core::own_combos::{Imported, MAX_FILE_BYTES, MAX_INPUT, MAX_NAME, MAX_TIP, OwnCombo, check_command, too_big};
use sf6_core::progress::toggle_learned;
use wasm_bindgen_futures::{JsFuture, spawn_local};

use crate::bridge;
use crate::components::backup::download;
use crate::components::combo_row::ComboRow;
use crate::components::input_string::InputString;
use crate::state::{AppState, use_app};

/// Motivos listados quando parte do arquivo não serve.
const SHOWN: usize = 5;

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// O que entrou, onde, e o que ficou de fora.
fn report(got: &Imported, game: &Game) -> String {
    let mut fighters: Vec<(String, usize)> = Vec::new();
    for c in &got.added {
        let who = content_for(&c.game).get_character(&c.fighter).map_or(c.fighter.clone(), |x| x.name.clone());
        let who = if c.game == game.id { who } else { format!("{who} (outro jogo)") };
        match fighters.iter_mut().find(|(name, _)| *name == who) {
            Some(x) => x.1 += 1,
            None => fighters.push((who, 1)),
        }
    }
    let mut text = if got.added.is_empty() {
        "Nenhum combo novo.".to_owned()
    } else {
        let places: Vec<String> = fighters.iter().map(|(who, n)| format!("{n} em {who}")).collect();
        format!("{}: {}.", plural(got.added.len(), "combo entrou", "combos entraram"), places.join(", "))
    };
    if got.repeated > 0 {
        text.push_str(&format!(" {}.", plural(got.repeated, "você já tinha", "você já tinha")));
    }
    if !got.refused.is_empty() {
        text.push_str(&format!(" {}:", plural(got.refused.len(), "ficou de fora", "ficaram de fora")));
    }
    text
}

#[derive(Clone, Default, PartialEq)]
struct Message {
    text: String,
    list: Vec<String>,
    bad: bool,
}

impl Message {
    fn bad(text: String) -> Option<Message> {
        Some(Message { text, bad: true, ..Message::default() })
    }

    fn good(text: String) -> Option<Message> {
        Some(Message { text, ..Message::default() })
    }
}

#[component]
pub fn OwnCombosBlock(character: &'static Character) -> impl IntoView {
    let s = use_app();
    let game = s.current_game();
    // o combo no formulário; id vazio é um novo
    let editing = RwSignal::new(None::<OwnCombo>);
    let message = RwSignal::new(None::<Message>);
    let asking = RwSignal::new(None::<String>);
    let new_button = NodeRef::<Button>::new();
    let list = move || by_difficulty(s.own_combos_of(character));
    let focus_new = move || {
        request_animation_frame(move || {
            if let Some(Some(b)) = new_button.try_get_untracked() {
                let _ = b.focus();
            }
        })
    };

    let remove = move |id: &str| {
        let gone = s.change_own(|own| {
            own.remove(id);
            Ok(())
        });
        match gone {
            Ok(()) => {
                if s.progress.with_untracked(|p| p.learned.iter().any(|x| x == id)) {
                    s.progress.update(|p| *p = toggle_learned(p, id));
                }
                s.history.update(|h| h.forget(id));
                if editing.with_untracked(|e| e.as_ref().is_some_and(|e| e.id == id)) {
                    editing.set(None);
                }
                message.set(Message::good("Combo apagado.".to_owned()));
                focus_new();
            }
            Err(e) => message.set(Message::bad(e)),
        }
    };
    let extra = move |id: String| {
        let (edit_id, ask_id) = (id.clone(), id.clone());
        let asked = move || asking.with(|a| a.as_ref() == Some(&ask_id));
        view! {
            <button
                type="button"
                class="btn btn--secondary btn--small"
                on:click=move |_| {
                    message.set(None);
                    editing.set(s.own.with_untracked(|own| own.get(&edit_id).cloned()));
                }
            >
                "Editar"
            </button>
            <button
                type="button"
                class="btn btn--secondary btn--small"
                on:click=move |_| {
                    if asking.with_untracked(|a| a.as_ref() == Some(&id)) {
                        asking.set(None);
                        remove(&id);
                    } else {
                        asking.set(Some(id.clone()));
                    }
                }
            >
                {move || if asked() { "Apagar mesmo?" } else { "Apagar" }}
            </button>
        }
    };
    let row = move |combo: &'static Combo| {
        let id = combo.id.clone();
        view! { <ComboRow combo=combo extra=ViewFn::from(move || extra(id.clone())) /> }
    };

    let done = move |saved: Option<String>| {
        editing.set(None);
        message.set(saved.and_then(|name| Message::good(format!("Combo guardado: {name}."))));
        focus_new();
    };

    let export = move |_| {
        let text = s.own.with_untracked(|own| own.export(game.id, &character.id));
        if bridge::available() {
            spawn_local(async move {
                let args =
                    bridge::args(&[("fighter", character.id.as_str().into()), ("contents", text.as_str().into())]);
                let done = match bridge::invoke("save_combos", args).await {
                    Ok(path) => Message::good(format!("Combos salvos em {}.", path.as_string().unwrap_or_default())),
                    Err(_) => Message::bad("Não deu para salvar o arquivo na pasta Downloads.".to_owned()),
                };
                let _ = message.try_set(done);
            });
        } else {
            let name = format!("hit-confirm-combos-{}.json", character.id);
            message.set(match download(&name, &text) {
                Some(()) => Message::good(format!("Combos baixados: {name}.")),
                None => Message::bad("Não deu para baixar o arquivo.".to_owned()),
            });
        }
    };
    let file = NodeRef::<Input>::new();
    let import = move |_| {
        let Some(input) = file.get_untracked() else { return };
        let Some(f) = input.files().and_then(|l| l.get(0)) else { return };
        // escolher o mesmo arquivo de novo também dispara
        input.set_value("");
        // o tamanho é conferido antes de ler
        if f.size() > MAX_FILE_BYTES as f64 {
            return message.set(Message::bad(too_big()));
        }
        let text = f.text();
        spawn_local(async move {
            let text = JsFuture::from(text).await.ok().and_then(|v| v.as_string()).unwrap_or_default();
            let done = match s.change_own(|own| own.import(&text)) {
                Ok(got) => {
                    let mut list: Vec<String> = got.refused.iter().take(SHOWN).cloned().collect();
                    if got.refused.len() > SHOWN {
                        list.push(format!("e mais {}", got.refused.len() - SHOWN));
                    }
                    Some(Message { text: report(&got, game), list, bad: got.added.is_empty() && got.repeated == 0 })
                }
                Err(e) => Message::bad(e),
            };
            let _ = message.try_set(done);
        });
    };

    view! {
        <section class="block own" aria-labelledby="meus-combos">
            <h2 id="meus-combos">"Meus combos"</h2>
            {move || {
                let list = list();
                if list.is_empty() {
                    view! {
                        <p class="sheet__hint">
                            {format!("Escreva as suas rotas de {} ou importe o arquivo de alguém.", character.name)}
                        </p>
                    }
                    .into_any()
                } else {
                    view! { <ul class="combos">{list.into_iter().map(row).collect_view()}</ul> }.into_any()
                }
            }}
            {move || editing.get().map(|combo| view! {
                <Editor
                    combo=combo
                    game=game
                    on_done=done
                />
            })}
            <div class="backup__row own__row">
                <button
                    type="button"
                    class="btn btn--secondary btn--small"
                    node_ref=new_button
                    on:click=move |_| {
                        message.set(None);
                        editing.set(Some(OwnCombo {
                            game: game.id.to_owned(),
                            fighter: character.id.clone(),
                            difficulty: 1,
                            ..OwnCombo::default()
                        }));
                    }
                >
                    "Escrever um combo"
                </button>
                <label class="btn btn--secondary btn--small backup__file">
                    "Importar combos"
                    <input type="file" accept=".json,application/json" node_ref=file on:change=import />
                </label>
                {move || (!list().is_empty()).then(|| view! {
                    <button type="button" class="btn btn--secondary btn--small" on:click=export>"Exportar combos"</button>
                })}
            </div>
            <div aria-live="polite">
                {move || message.get().map(|m| view! {
                    <p class="backup__status" class:backup__status--error=m.bad>{m.text}</p>
                    <ul class="own__refused">{m.list.into_iter().map(|x| view! { <li>{x}</li> }).collect_view()}</ul>
                })}
            </div>
        </section>
    }
}

/// Como o comando vai aparecer, ou o que falta nele.
fn preview(game: &'static Game, text: RwSignal<String>, modern: bool) -> impl IntoView {
    move || {
        let text = text.get();
        if text.trim().is_empty() {
            return None;
        }
        Some(match check_command(game.id, &text, modern, MAX_INPUT) {
            Ok(input) => view! { <div class="own__preview"><InputString input=input modern=modern /></div> }.into_any(),
            Err(e) => view! { <p class="own__wrong">{e}</p> }.into_any(),
        })
    }
}

#[component]
fn Editor(
    combo: OwnCombo,
    game: &'static Game,
    /// O nome do combo guardado, ou `None` se a pessoa desistiu.
    #[prop(into)]
    on_done: Callback<Option<String>>,
) -> impl IntoView {
    let s: AppState = use_app();
    let name = RwSignal::new(combo.name.clone());
    let input = RwSignal::new(combo.input.clone());
    let modern = RwSignal::new(combo.modern.clone().unwrap_or_default());
    let difficulty = RwSignal::new(combo.difficulty);
    let tip = RwSignal::new(combo.tip.clone());
    let error = RwSignal::new(None::<String>);
    let first = NodeRef::<Input>::new();
    Effect::new(move |_| {
        if let Some(field) = first.get() {
            let _ = field.focus();
        }
    });
    let title = if combo.id.is_empty() { "Combo novo" } else { "Mudar o combo" };
    let base = StoredValue::new(combo);
    let save = move |e: SubmitEvent| {
        e.prevent_default();
        let combo = OwnCombo {
            name: name.get_untracked(),
            input: input.get_untracked(),
            modern: Some(modern.get_untracked()),
            difficulty: difficulty.get_untracked(),
            tip: tip.get_untracked(),
            ..base.get_value()
        };
        let saved = s.change_own(|own| {
            let id = own.put(combo)?;
            Ok(own.get(&id).map(|c| c.name.clone()).unwrap_or_default())
        });
        match saved {
            Ok(name) => {
                if base.with_value(|old| !old.id.is_empty() && old.input != input.get_untracked()) {
                    base.with_value(|old| s.history.update(|h| h.forget_rhythm(&old.id)));
                }
                on_done.run(Some(name));
            }
            Err(e) => error.set(Some(e)),
        }
    };
    let text = |label: &'static str, value: RwSignal<String>, max: usize, hint: &'static str, node: NodeRef<Input>| {
        view! {
            <label>
                <span>{label}</span>
                <input
                    node_ref=node
                    type="text"
                    maxlength=max.to_string()
                    placeholder=hint
                    autocomplete="off"
                    spellcheck="false"
                    prop:value=move || value.get()
                    on:input=move |e| value.set(event_target_value(&e))
                />
            </label>
        }
    };
    let example = match game.id {
        "tekken8" => "df+2, 1 > dash",
        "ggst" => "c.S > 5H > 236K",
        "gbvsr" => "c.HHH > 236H",
        "2xko" => "5M > 2H > 9jc > j.H > j.S1",
        "bbcf" => "5B > 5C > 236C",
        _ => "2MK > 236HP",
    };
    let commands = if game.has_modern { "Golpes no Clássico" } else { "Golpes" };
    view! {
        <form class="own__form" aria-label=title on:submit=save>
            <h3>{title}</h3>
            {text("Nome", name, MAX_NAME, "Minha punição no canto", first)}
            {text(commands, input, MAX_INPUT, example, NodeRef::new())}
            {preview(game, input, false)}
            <p class="sheet__hint">
                "Use > para cancelar, vírgula para link e ~ para emendar. São os sinais da legenda."
            </p>
            {game.has_modern.then(|| view! {
                <label>
                    <span>{format!("Golpes no {} (se quiser)", game.modern_label)}</span>
                    <input
                        type="text"
                        maxlength=MAX_INPUT.to_string()
                        autocomplete="off"
                        spellcheck="false"
                        prop:value=move || modern.get()
                        on:input=move |e| modern.set(event_target_value(&e))
                    />
                </label>
                {preview(game, modern, true)}
            })}
            <label>
                <span>"Dificuldade"</span>
                <select on:change=move |e| {
                    if let Ok(d) = event_target_value(&e).parse() {
                        difficulty.set(d);
                    }
                }>
                    {[1u8, 2, 3]
                        .map(|d| view! {
                            <option value=d.to_string() prop:selected=move || difficulty.get() == d>{difficulty_label(d)}</option>
                        })
                        .collect_view()}
                </select>
            </label>
            {text("Dica (se quiser)", tip, MAX_TIP, "Só perto do canto", NodeRef::new())}
            {move || error.get().map(|e| view! { <p class="sheet__error" role="alert">{e}</p> })}
            <div class="backup__row">
                <button type="submit" class="btn btn--primary btn--small">"Guardar combo"</button>
                <button type="button" class="link" on:click=move |_| on_done.run(None)>"Cancelar"</button>
            </div>
        </form>
    }
}
