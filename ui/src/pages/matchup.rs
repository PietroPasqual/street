//! Ficha de matchup: o que reler antes da luta, como responder a cada golpe do rival e os replays guardados.
use leptos::ev::SubmitEvent;
use leptos::html::Input;
use leptos::prelude::*;
use sf6_core::data::{Character, Move};
use sf6_core::own_combos::check_command;
use sf6_core::progress::ControlMode;
use sf6_core::sheets::{
    Answer, MAX_ANSWERS, MAX_COMMAND, MAX_LINE, MAX_REMINDERS, MAX_REPLAYS, Pair, Replay, Sheet, Source, clock_label,
    read_replay, video_url,
};
use sf6_core::text::clean_line;

use crate::bridge;
use crate::components::art::Face;
use crate::components::character_options::CharacterOptions;
use crate::components::combo_row::copy;
use crate::components::input_string::InputString;
use crate::state::{AppState, PageId, use_app};

/// A ficha aberta e o jeito de mudá-la.
#[derive(Clone, Copy)]
struct Open {
    s: AppState,
    pair: Memo<Pair>,
    sheet: Memo<Sheet>,
}

impl Open {
    /// Muda e guarda; se não couber, avisa.
    fn change(self, change: impl FnOnce(&mut Sheet)) -> bool {
        match self.s.change_sheet(&self.pair.get_untracked(), change) {
            Ok(()) => true,
            Err(e) => {
                self.s.toasts.failed(e);
                false
            }
        }
    }
}

/// Limpa os campos e volta ao primeiro, para escrever o próximo.
fn start_over(fields: &[RwSignal<String>], first: NodeRef<Input>) {
    fields.iter().for_each(|f| f.set(String::new()));
    if let Some(field) = first.get_untracked() {
        let _ = field.focus();
    }
}

#[component]
fn Field(
    label: &'static str,
    value: RwSignal<String>,
    max: usize,
    #[prop(optional)] placeholder: &'static str,
    #[prop(optional)] list: &'static str,
    #[prop(optional)] node_ref: NodeRef<Input>,
    #[prop(optional)] wide: bool,
) -> impl IntoView {
    view! {
        <label class:sheet__wide=wide>
            <span>{label}</span>
            <input
                node_ref=node_ref
                type="text"
                maxlength=max.to_string()
                placeholder=placeholder
                list=(!list.is_empty()).then_some(list)
                autocomplete="off"
                spellcheck="false"
                prop:value=move || value.get()
                on:input=move |e| value.set(event_target_value(&e))
            />
        </label>
    }
}

fn problem(error: RwSignal<Option<String>>) -> impl IntoView {
    move || error.get().map(|e| view! { <p class="sheet__error" role="alert">{e}</p> })
}

#[component]
pub fn Matchup(pair: Option<String>) -> impl IntoView {
    let s = use_app();
    let content = s.content();
    let game = s.current_game();
    s.load_sheets();
    let (me, rival) = pair.as_deref().and_then(|p| p.split_once('/')).unwrap_or_default();
    let known = |id: &str| content.get_character(id).map(|c| c.id.clone());
    let me = RwSignal::new(known(me).unwrap_or_else(|| untrack(|| s.my_fighter()).id.clone()));
    let rival = RwSignal::new(known(rival).unwrap_or_default());
    let pair = Memo::new(move |_| Pair::new(game.id, &me.get(), &rival.get()));
    let open = Open { s, pair, sheet: Memo::new(move |_| s.sheet(&pair.get())) };
    let mine = move || content.get_character(&me.get());
    let theirs = move || content.get_character(&rival.get());
    let title = move || match (mine(), theirs()) {
        (Some(a), Some(b)) => format!("{} contra {}", a.name, b.name),
        (Some(a), None) => format!("{} contra qualquer um", a.name),
        _ => String::new(),
    };
    let face = |c: Option<&'static Character>| c.map(|c| view! { <Face id=c.id.clone() class="sheet__face" /> });
    view! {
        <div class="page sheet">
            <header class="page__header">
                <h1>"Ficha de matchup"</h1>
                <p class="page__lede">
                    "Para reler antes da luta. Você escreve, o app só guarda: ele não sabe contra quem você está jogando."
                </p>
            </header>
            <form class="filters" on:submit=|e| e.prevent_default()>
                <label>
                    <span>"Você joga de"</span>
                    <select on:change=move |e| me.set(event_target_value(&e))>
                        <CharacterOptions characters=content.characters().iter().collect() selected=me />
                    </select>
                </label>
                <label>
                    <span>"Contra"</span>
                    <select on:change=move |e| rival.set(event_target_value(&e))>
                        <option value="" prop:selected=move || rival.with(String::is_empty)>"Qualquer um"</option>
                        <CharacterOptions characters=content.characters().iter().collect() selected=rival />
                    </select>
                </label>
            </form>
            <h2 class="sheet__title" data-testid="par">
                {move || face(mine())}
                {title}
                {move || face(theirs())}
            </h2>
            // trocar de par limpa o que estava meio escrito
            {move || {
                pair.track();
                view! {
                    <Reminders open=open />
                    <Answers open=open me=mine() rival=theirs() />
                    <Replays open=open />
                }
            }}
            {move || theirs().map(|c| view! {
                <button type="button" class="link" on:click=move |_| s.go(PageId::Personagem, Some(c.id.clone()))>
                    {format!("Ver a página de {}", c.name)}
                </button>
            })}
        </div>
    }
}

#[component]
fn Reminders(open: Open) -> impl IntoView {
    let text = RwSignal::new(String::new());
    let first = NodeRef::<Input>::new();
    let count = move || open.sheet.with(|x| x.reminders.len());
    let add = move |e: SubmitEvent| {
        e.prevent_default();
        let line = clean_line(&text.get_untracked(), MAX_LINE);
        if !line.is_empty() && open.change(|x| x.reminders.push(line)) {
            start_over(&[text], first);
        }
    };
    view! {
        <section class="block" aria-labelledby="ficha-lembretes">
            <h2 id="ficha-lembretes">"Antes de começar"</h2>
            <ol class="sheet__reminders">
                {move || open.sheet.with(|x| x.reminders.iter().enumerate().map(|(i, text)| view! {
                    <li>
                        <span>{text.clone()}</span>
                        <button
                            type="button"
                            class="link"
                            aria-label=format!("Apagar o lembrete {}", i + 1)
                            on:click=move |_| {
                                open.change(|x| {
                                    x.reminders.remove(i);
                                });
                            }
                        >
                            "Apagar"
                        </button>
                    </li>
                }).collect_view())}
            </ol>
            <Show
                when=move || { count() < MAX_REMINDERS }
                fallback=|| view! { <p class="sheet__hint">"Cinco é o limite: mais que isso não dá tempo de reler."</p> }
            >
                <form class="filters sheet__form" on:submit=add>
                    <Field
                        label="Novo lembrete"
                        value=text
                        max=MAX_LINE
                        placeholder="Ele pula depois de defender no canto"
                        node_ref=first
                        wide=true
                    />
                    <button type="submit" class="btn btn--secondary btn--small">"Guardar lembrete"</button>
                </form>
                <p class="sheet__hint">
                    {move || match count() {
                        0 => "Escreva de 3 a 5, curtos: o que você sempre esquece nesta luta.",
                        1 | 2 => "Três costumam bastar para entrar focado.",
                        _ => "",
                    }}
                </p>
            </Show>
        </section>
    }
}

/// Os golpes do lutador, para completar enquanto se digita.
fn suggestions(id: &'static str, fighter: Option<&'static Character>) -> impl IntoView {
    let mut own: Vec<&'static Move> = Vec::new();
    for mv in fighter.into_iter().flat_map(|c| c.key_moves.iter().chain(&c.specials).chain(&c.supers)) {
        if mv.input.chars().count() <= MAX_COMMAND && !own.iter().any(|x| x.input == mv.input) {
            own.push(mv);
        }
    }
    let options = own.into_iter().map(|m| view! { <option value=m.input.clone()>{m.name.clone()}</option> });
    view! { <datalist id=id>{options.collect_view()}</datalist> }
}

#[component]
fn Answers(open: Open, me: Option<&'static Character>, rival: Option<&'static Character>) -> impl IntoView {
    let s = open.s;
    let game = s.current_game();
    let [theirs, mine, note] = [(); 3].map(|()| RwSignal::new(String::new()));
    let error = RwSignal::new(None::<String>);
    let first = NodeRef::<Input>::new();
    let modern = move || s.control_mode() == ControlMode::Modern;
    let add = move |e: SubmitEvent| {
        e.prevent_default();
        let modern = untrack(modern);
        // o golpe do rival fica sempre no Clássico, que é como todo mundo o chama
        let read = check_command(game.id, &theirs.get_untracked(), false, MAX_COMMAND)
            .map_err(|e| format!("Golpe do rival: {e}"))
            .and_then(|theirs| {
                let mine = check_command(game.id, &mine.get_untracked(), modern, MAX_COMMAND)
                    .map_err(|e| format!("Sua resposta: {e}"))?;
                Ok(Answer { theirs, mine, modern, note: note.get_untracked() })
            });
        match read {
            Ok(answer) => {
                error.set(None);
                if open.change(|x| x.answers.push(answer)) {
                    start_over(&[theirs, mine, note], first);
                }
            }
            Err(e) => error.set(Some(e)),
        }
    };
    view! {
        <section class="block" aria-labelledby="ficha-respostas">
            <h2 id="ficha-respostas">"Golpe do rival e a sua resposta"</h2>
            <ul class="sheet__answers">
                {move || open.sheet.with(|x| x.answers.iter().enumerate().map(|(i, a)| view! {
                    <li>
                        <InputString input=a.theirs.clone() />
                        <span class="sheet__to"><span class="sr">"sua resposta:"</span></span>
                        <InputString input=a.mine.clone() modern=a.modern />
                        <span class="sheet__note">{a.note.clone()}</span>
                        <button
                            type="button"
                            class="link"
                            aria-label=format!("Apagar a resposta a {}", a.theirs)
                            on:click=move |_| {
                                open.change(|x| {
                                    x.answers.remove(i);
                                });
                            }
                        >
                            "Apagar"
                        </button>
                    </li>
                }).collect_view())}
            </ul>
            <Show
                when=move || open.sheet.with(|x| x.answers.len() < MAX_ANSWERS)
                fallback=|| view! { <p class="sheet__hint">"A ficha está cheia de respostas. Apague uma para guardar outra."</p> }
            >
                <form class="filters sheet__form" on:submit=add>
                    <Field
                        label="Golpe do rival"
                        value=theirs
                        max=MAX_COMMAND
                        list="golpes-rival"
                        node_ref=first
                    />
                    <Field label="Sua resposta" value=mine max=MAX_COMMAND list="golpes-meus" />
                    <Field
                        label="Quando (se quiser)"
                        value=note
                        max=MAX_LINE
                        placeholder="Só depois de defender"
                        wide=true
                    />
                    <button type="submit" class="btn btn--secondary btn--small">"Guardar resposta"</button>
                </form>
                {problem(error)}
                {move || modern().then(|| view! {
                    <p class="sheet__hint">
                        {format!("O golpe do rival vai no Clássico; a sua resposta, nos botões do {}.", game.modern_label)}
                    </p>
                })}
                {suggestions("golpes-rival", rival)}
                // as sugestões estão escritas no Clássico
                {move || suggestions("golpes-meus", me.filter(|_| !modern()))}
            </Show>
        </section>
    }
}

/// O vídeo abre no navegador da pessoa: pela casca, que monta o endereço, ou por um link comum.
fn video(s: AppState, id: &str, at: Option<u32>) -> AnyView {
    let label =
        at.map_or_else(|| "Abrir no YouTube".to_owned(), |at| format!("Abrir no YouTube em {}", clock_label(at)));
    if bridge::available() {
        let id = id.to_owned();
        let open = move |_| {
            let mut args = vec![("id", id.as_str().into())];
            args.extend(at.map(|at| ("at", at.into())));
            let args = bridge::args(&args);
            wasm_bindgen_futures::spawn_local(async move {
                if bridge::invoke("open_video", args).await.is_err() {
                    s.toasts.failed("Não deu para abrir o navegador.");
                }
            });
        };
        view! { <button type="button" class="link" on:click=open>{label}</button> }.into_any()
    } else {
        view! { <a class="link" href=video_url(id, at) target="_blank" rel="noopener noreferrer">{label}</a> }
            .into_any()
    }
}

#[component]
fn Replays(open: Open) -> impl IntoView {
    let s = open.s;
    let cfn = s.current_game().id == "sf6";
    let [source, at, note] = [(); 3].map(|()| RwSignal::new(String::new()));
    let error = RwSignal::new(None::<String>);
    let first = NodeRef::<Input>::new();
    let add = move |e: SubmitEvent| {
        e.prevent_default();
        match read_replay(&source.get_untracked(), &at.get_untracked(), &note.get_untracked(), cfn) {
            Ok(replay) => {
                error.set(None);
                if open.change(|x| x.replays.push(replay)) {
                    start_over(&[source, at, note], first);
                }
            }
            Err(e) => error.set(Some(e)),
        }
    };
    let row = move |i: usize, r: &Replay| {
        let what = match &r.source {
            Source::Cfn(code) => {
                let text = code.clone();
                let when = r.at.map(|at| format!(" em {}", clock_label(at)));
                view! {
                    <span>"Código "<code class="sheet__code">{code.clone()}</code>{when}</span>
                    <button
                        type="button"
                        class="link"
                        aria-label=format!("Copiar o código {code}")
                        on:click=move |_| copy(s, text.clone(), "Código copiado")
                    >
                        "Copiar"
                    </button>
                }
                .into_any()
            }
            Source::Youtube(id) => video(s, id, r.at),
        };
        view! {
            <li>
                {what}
                <span class="sheet__note">{r.note.clone()}</span>
                <button
                    type="button"
                    class="link"
                    aria-label=format!("Apagar o replay {}", i + 1)
                    on:click=move |_| {
                        open.change(|x| {
                            x.replays.remove(i);
                        });
                    }
                >
                    "Apagar"
                </button>
            </li>
        }
    };
    view! {
        <section class="block" aria-labelledby="ficha-replays">
            <h2 id="ficha-replays">"Replays"</h2>
            <ul class="sheet__replays">
                {move || open.sheet.with(|x| x.replays.iter().enumerate().map(|(i, r)| row(i, r)).collect_view())}
            </ul>
            <Show
                when=move || open.sheet.with(|x| x.replays.len() < MAX_REPLAYS)
                fallback=|| view! { <p class="sheet__hint">"A ficha está cheia de replays. Apague um para guardar outro."</p> }
            >
                <form class="filters sheet__form" on:submit=add>
                    <Field
                        label=if cfn { "Código do CFN ou link do YouTube" } else { "Link do YouTube" }
                        value=source
                        max=200
                        placeholder="https://youtu.be/..."
                        node_ref=first
                        wide=true
                    />
                    <Field label="Momento" value=at max=9 placeholder="04:12" />
                    <Field label="O que olhar" value=note max=MAX_LINE placeholder="Safejump no canto" wide=true />
                    <button type="submit" class="btn btn--secondary btn--small">"Guardar replay"</button>
                </form>
                {problem(error)}
                <p class="sheet__hint">"O app guarda só o endereço. O vídeo abre no seu navegador."</p>
            </Show>
        </section>
    }
}
