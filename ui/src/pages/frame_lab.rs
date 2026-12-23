//! Frames do SF6 fora da partida: a tabela com o que mudou no patch, o que pune, o okizeme e o quiz.
use leptos::ev::KeyboardEvent;
use leptos::html::Button;
use leptos::prelude::*;
use sf6_core::data::{Character, characters, get_character, normalize};
use sf6_core::moves::{
    Field, FrameMove, blockable, changed_moves, frames, knockdowns, moves_of, okis, punish_combos, punishers,
};
use sf6_core::progress::ControlMode;
use sf6_core::quiz::{Dice, FrameQuestion, OnBlock, frame_question};
use wasm_bindgen::JsCast;

use crate::components::art::Face;
use crate::components::character_options::CharacterOptions;
use crate::components::input_string::InputString;
use crate::components::rolling_number::RollingNumber;
use crate::components::stepper::Stepper;
use crate::state::{PageId, use_app};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Table,
    Punish,
    Oki,
    Quiz,
}

impl Tab {
    pub const ALL: [Tab; 4] = [Tab::Table, Tab::Punish, Tab::Oki, Tab::Quiz];

    pub fn id(self) -> &'static str {
        match self {
            Tab::Table => "tabela",
            Tab::Punish => "punicao",
            Tab::Oki => "okizeme",
            Tab::Quiz => "quiz",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Tab::Table => "Tabela de golpes",
            Tab::Punish => "O que pune",
            Tab::Oki => "Okizeme",
            Tab::Quiz => "Plus, Safe ou Punível?",
        }
    }

    /// Outros nomes pelos quais a pessoa procura no Ctrl+K.
    pub fn aliases(self) -> &'static str {
        match self {
            Tab::Table => "frame data frames patch mudanças diff startup",
            Tab::Punish => "punish finder punição calculadora defesa",
            Tab::Oki => "oki frame kill meaty levantada calculadora",
            Tab::Quiz => "quiz frame data memória treino",
        }
    }

    fn lede(self) -> &'static str {
        match self {
            Tab::Table => "Os números de cada golpe, em frames (60 por segundo), e o que mudou no último patch.",
            Tab::Punish => "Você defendeu. Escolha o golpe do rival e veja o que alcança a tempo.",
            Tab::Oki => "O rival caiu. Veja o que fazer até ele levantar para o seu golpe já estar ativo.",
            Tab::Quiz => "O rival fez o golpe e você defendeu. Decore de quem é a vez, para não pensar na hora.",
        }
    }
}

/// A escolha do lutador, com os mains em cima.
#[component]
fn Pick(label: &'static str, value: RwSignal<String>) -> impl IntoView {
    view! {
        <label>
            <span>{label}</span>
            <select class="fighters" on:change=move |e| value.set(event_target_value(&e))>
                <CharacterOptions characters=characters().iter().collect() selected=value />
            </select>
        </label>
    }
}

/// Um golpe com um número: escolhido numa lista, ou o número digitado direto.
#[component]
fn MoveOrNumber(
    /// Rótulo da lista e do campo de número.
    labels: (&'static str, &'static str),
    #[prop(into)] options: Signal<Vec<(String, String)>>,
    picked: RwSignal<String>,
    typed: RwSignal<String>,
    /// O número que está valendo, do golpe ou digitado.
    #[prop(into)]
    now: Signal<u32>,
) -> impl IntoView {
    view! {
        <label class="lab__chosen">
            <span>{labels.0}</span>
            <select on:change=move |e| {
                typed.set(String::new());
                picked.set(event_target_value(&e));
            }>
                {move || {
                    options
                        .get()
                        .into_iter()
                        .map(|(value, text)| {
                            let own = value.clone();
                            view! { <option value=value prop:selected=move || picked.get() == own>{text}</option> }
                        })
                        .collect_view()
                }}
            </select>
        </label>
        <Stepper id="frames-numero" label=labels.1 typed=typed now=now max=MAX_NUMBER />
    }
}

/// Nenhuma vantagem do jogo passa disto.
const MAX_NUMBER: u32 = 150;

/// O número digitado, quando há um que faça sentido.
fn number(typed: &str) -> Option<u32> {
    typed.trim().parse::<u32>().ok().filter(|&n| n <= MAX_NUMBER)
}

/// Acha o golpe pelo lugar dele na lista: a wiki repete o mesmo comando em versões diferentes.
fn at(list: &[&'static FrameMove], picked: &str) -> Option<&'static FrameMove> {
    picked.parse::<usize>().ok().and_then(|i| list.get(i)).or(list.first()).copied()
}

fn options(list: &[&'static FrameMove], field: Field) -> Vec<(String, String)> {
    list.iter()
        .enumerate()
        .map(|(i, m)| (i.to_string(), format!("{} · {}: {}", m.input, m.name, m.get(field))))
        .collect()
}

/// O comando do golpe nos botões que a pessoa usa.
fn command(m: &'static FrameMove, modern: bool) -> impl IntoView {
    let modern = modern && !m.modern.is_empty();
    view! { <InputString input=m.command(modern).unwrap_or(&m.input).to_owned() modern=modern /> }
}

fn is_modern() -> bool {
    use_app().control_mode() == ControlMode::Modern
}

#[component]
pub fn FrameLab(tab: Option<String>) -> impl IntoView {
    let s = use_app();
    let tab = RwSignal::new(Tab::ALL.into_iter().find(|t| Some(t.id()) == tab.as_deref()).unwrap_or(Tab::Table));
    // os mesmos dois lutadores valem nas quatro abas
    let me = RwSignal::new(untrack(|| s.my_fighter()).id.clone());
    let rival = RwSignal::new(characters()[0].id.clone());

    let on_key = move |e: KeyboardEvent, i: usize| {
        let n = Tab::ALL.len();
        let next = match e.key().as_str() {
            "ArrowRight" => (i + 1) % n,
            "ArrowLeft" => (i + n - 1) % n,
            "Home" => 0,
            "End" => n - 1,
            _ => return,
        };
        e.prevent_default();
        tab.set(Tab::ALL[next]);
        if let Some(el) = document().get_element_by_id(&format!("aba-{}", Tab::ALL[next].id()))
            && let Ok(el) = el.dyn_into::<web_sys::HtmlElement>()
        {
            let _ = el.focus();
        }
    };
    let tabs = Tab::ALL
        .into_iter()
        .enumerate()
        .map(|(i, t)| {
            view! {
                <button
                    id=format!("aba-{}", t.id())
                    role="tab"
                    type="button"
                    aria-selected=move || (tab.get() == t).to_string()
                    aria-controls="frames-painel"
                    tabindex=move || if tab.get() == t { "0" } else { "-1" }
                    on:click=move |_| tab.set(t)
                    on:keydown=move |e| on_key(e, i)
                >
                    {t.title()}
                </button>
            }
        })
        .collect_view();
    let f = frames();
    view! {
        <div class="page lab">
            <header class="page__header">
                <h1>"Frames"</h1>
                <p class="page__lede">{move || tab.get().lede()}</p>
            </header>
            <div role="tablist" aria-label="Ferramentas de frames" class="segmented tabs">{tabs}</div>
            <section id="frames-painel" role="tabpanel" aria-labelledby=move || format!("aba-{}", tab.get().id())>
                {move || match tab.get() {
                    Tab::Table => view! { <Table me=me /> }.into_any(),
                    Tab::Punish => view! { <Punish me=me rival=rival /> }.into_any(),
                    Tab::Oki => view! { <Okizeme me=me /> }.into_any(),
                    Tab::Quiz => view! { <FrameQuiz me=me /> }.into_any(),
                }}
            </section>
            <p class="lab__source">
                {format!(
                    "Números da wiki SuperCombo, lidos em {}, com o jogo no patch {} ({}). Confira no Training Mode.",
                    f.checked,
                    f.patch,
                    f.date,
                )}
            </p>
        </div>
    }
}

const COLUMNS: [Field; 6] = [Field::Startup, Field::Active, Field::Recovery, Field::Hit, Field::Block, Field::Cancel];

fn cell(m: &'static FrameMove, field: Field) -> impl IntoView {
    let show = |t: &str| if t.is_empty() { "—".to_owned() } else { t.to_owned() };
    let old = m.changed.get(&field).map(|old| view! { <span class="lab__old">{format!(" era {}", show(old))}</span> });
    let changed = old.is_some();
    view! { <td class:lab__changed=changed>{show(m.get(field))} {old}</td> }
}

#[component]
fn Table(me: RwSignal<String>) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let only_changed = RwSignal::new(false);
    let changes = Memo::new(move |_| changed_moves(&me.get()).count());
    let shown = move || {
        let q = normalize(&query.get());
        moves_of(&me.get())
            .iter()
            .filter(|m| !only_changed.get() || !m.changed.is_empty())
            .filter(|m| [&m.input, &m.name, &m.modern].iter().any(|x| normalize(x).contains(&q)))
            .collect::<Vec<_>>()
    };
    let patch = &frames().patch;
    view! {
        <form class="filters" on:submit=|e| e.prevent_default()>
            <Pick label="Lutador" value=me />
            <label>
                <span>"Buscar golpe"</span>
                <input
                    type="search"
                    placeholder="2MK, Hadoken..."
                    prop:value=move || query.get()
                    on:input=move |e| query.set(event_target_value(&e))
                />
            </label>
            <label class="check">
                <input
                    type="checkbox"
                    prop:checked=move || only_changed.get()
                    on:change=move |e| only_changed.set(event_target_checked(&e))
                />
                <span>"Só o que mudou no patch"</span>
            </label>
        </form>
        <p class="lab__patch" role="status">
            {move || match changes.get() {
                0 => format!("A nota oficial e a wiki ainda não registram mudança de frames deste lutador no patch {patch}."),
                1 => format!("1 golpe mudou desde o patch {patch}, pela nota oficial ou pela wiki. Pode ser também uma correção da wiki."),
                n => format!("{n} golpes mudaram desde o patch {patch}, pela nota oficial ou pela wiki. Pode ser também uma correção da wiki."),
            }}
        </p>
        {move || {
            let rows = shown();
            if rows.is_empty() {
                return view! { <p class="empty">"Nenhum golpe com esse filtro."</p> }.into_any();
            }
            let modern = is_modern();
            view! {
                <div class="lab__scroll" tabindex="0" role="region" aria-label="Tabela de golpes">
                    <table class="moves lab__table">
                        <thead>
                            <tr>
                                <th scope="col">"Golpe"</th>
                                <th scope="col">"Comando"</th>
                                {COLUMNS.map(|c| view! { <th scope="col">{c.label()}</th> }).collect_view()}
                            </tr>
                        </thead>
                        <tbody>
                            {rows
                                .into_iter()
                                .map(|m| {
                                    view! {
                                        <tr>
                                            <th scope="row">{m.name.clone()}</th>
                                            <td>{command(m, modern)}</td>
                                            {COLUMNS.map(|c| cell(m, c)).collect_view()}
                                        </tr>
                                    }
                                })
                                .collect_view()}
                        </tbody>
                    </table>
                </div>
            }
                .into_any()
        }}
    }
}

const KINDS: [&str; 4] = ["Supers", "Especiais", "Agarrões", "Golpes normais"];

fn kind(m: &FrameMove) -> &'static str {
    match m {
        m if m.is_super() => KINDS[0],
        m if m.is_throw() => KINDS[2],
        m if m.is_normal() => KINDS[3],
        _ => KINDS[1],
    }
}

/// Os golpes que punem, separados pelo que são. No Moderno, só os que têm comando lá.
fn punish_groups(me: &str, minus: u32, modern: bool) -> Vec<(&'static str, Vec<&'static FrameMove>)> {
    let all: Vec<_> = punishers(me, minus).into_iter().filter(|m| m.command(modern).is_some()).collect();
    KINDS
        .into_iter()
        .map(|title| (title, all.iter().copied().filter(|m| kind(m) == title).collect::<Vec<_>>()))
        .filter(|(_, list)| !list.is_empty())
        .collect()
}

/// O que pune um golpe defendido: os golpes que começam a tempo e os combos que saem deles.
#[component]
fn Punish(me: RwSignal<String>, rival: RwSignal<String>) -> impl IntoView {
    let s = use_app();
    let picked = RwSignal::new(String::new());
    let typed = RwSignal::new(String::new());
    // outro rival, outra lista
    Effect::new(move |before: Option<String>| {
        let now = rival.get();
        if before.is_some_and(|b| b != now) {
            picked.set(String::new());
            typed.set(String::new());
        }
        now
    });
    let list = Memo::new(move |_| blockable(&rival.get()));
    let on_block = move || {
        number(&typed.get())
            .map(|n| -(n as i32))
            .or_else(|| list.with(|l| at(l, &picked.get())).and_then(FrameMove::on_block))
            .unwrap_or(0)
    };
    view! {
        <form class="filters" on:submit=|e| e.prevent_default()>
            <Pick label="Rival" value=rival />
            <MoveOrNumber
                labels=("Golpe que você defendeu", "Ou quanto ele ficou negativo")
                options=Signal::derive(move || list.with(|l| options(l, Field::Block)))
                picked=picked
                typed=typed
                now=Signal::derive(move || u32::try_from(-on_block()).unwrap_or(0))
            />
            <Pick label="Você joga de" value=me />
        </form>
        {move || {
            let on_block = on_block();
            let verdict = OnBlock::of(on_block);
            let who = get_character(&me.get()).unwrap_or(&characters()[0]);
            let minus = u32::try_from(-on_block).unwrap_or(0);
            let modern = is_modern();
            let groups = punish_groups(&who.id, minus, modern);
            let combos: Vec<_> = punish_combos(who, minus, s.control_mode()).into_iter().take(6).collect();
            view! {
                <p class=format!("aside aside--{} lab__verdict", tone(verdict)) role="status">
                    <strong>{format!("{on_block:+}").replace("+0", "0")}" · "{verdict.label()}</strong>
                    {if groups.is_empty() {
                        format!(" {} não tem golpe que chegue a tempo.", who.name)
                    } else {
                        format!(" {} tem o que acertar em até {minus} frames:", who.name)
                    }}
                </p>
                {groups
                    .into_iter()
                    .map(|(title, moves)| {
                        view! {
                            <h2 class="lab__group">{title}</h2>
                            <ul class="lab__moves">
                                {moves
                                    .into_iter()
                                    .map(|m| {
                                        let start = m.startup().unwrap_or(0);
                                        view! {
                                            <li class="lab__move">
                                                {command(m, modern)}
                                                <span class="lab__name">{m.name.clone()}</span>
                                                <span class="lab__start">{format!("{start} frames")}</span>
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                        }
                    })
                    .collect_view()}
                {(!combos.is_empty()).then(|| view! {
                    <h2 class="lab__group">"Combos que começam assim"</h2>
                    <ul class="lab__combos">
                        {combos
                            .into_iter()
                            .map(|c| {
                                let mode = s.control_mode();
                                view! {
                                    <li>
                                        <div class="lab__combo">
                                            <strong>{c.name.clone()}</strong>
                                            {c.damage_for(mode).map(|d| view! { <span class="lab__start">{format!("{d} de dano")}</span> })}
                                            <button
                                                type="button"
                                                class="btn btn--go btn--small"
                                                on:click=move |_| s.go(PageId::Treino, Some(c.id.clone()))
                                            >
                                                "Treinar"
                                            </button>
                                        </div>
                                        <InputString
                                            input=c.input_for(mode).to_owned()
                                            modern=c.is_modern_in(mode)
                                            fighter=s.find_combo(&c.id).map(|(fighter, _)| fighter)
                                        />
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                })}
                <p class="lab__note">
                    "A conta é só de tempo. Um golpe que empurra você para longe pode ficar fora do alcance: teste no Training Mode."
                </p>
            }
        }}
    }
}

/// Quantas receitas aparecem antes de pedir todas.
const OKI_SHOWN: usize = 20;

/// Calculadora de okizeme: gasta a sobra da queda com corrida ou golpe no vazio, e o próximo golpe pega a levantada.
#[component]
fn Okizeme(me: RwSignal<String>) -> impl IntoView {
    let picked = RwSignal::new(String::new());
    let typed = RwSignal::new(String::new());
    let all = RwSignal::new(false);
    Effect::new(move |before: Option<String>| {
        let now = me.get();
        if before.is_some_and(|b| b != now) {
            picked.set(String::new());
            typed.set(String::new());
        }
        now
    });
    let list = Memo::new(move |_| knockdowns(&me.get()));
    let advantage = move || {
        number(&typed.get()).or_else(|| list.with(|l| at(l, &picked.get())).and_then(FrameMove::knockdown)).unwrap_or(0)
    };
    view! {
        <form class="filters" on:submit=|e| e.prevent_default()>
            <Pick label="Você joga de" value=me />
            <MoveOrNumber
                labels=("Golpe que derrubou", "Ou a vantagem da queda")
                options=Signal::derive(move || list.with(|l| options(l, Field::Hit)))
                picked=picked
                typed=typed
                now=Signal::derive(advantage)
            />
        </form>
        {move || {
            let kd = advantage();
            let modern = is_modern();
            let found: Vec<_> =
                okis(&me.get(), kd).into_iter().filter(|o| o.attack.command(modern).is_some()).collect();
            let total = found.len();
            let shown = if all.get() { total } else { OKI_SHOWN.min(total) };
            view! {
                <p class="aside lab__verdict" role="status">
                    <strong>{format!("KD +{kd}")}</strong>
                    {match total {
                        0 => " Nenhuma sequência simples encaixa certinho nesse tempo.".to_owned(),
                        1 => " 1 sequência deixa o golpe ativo no frame em que ele levanta.".to_owned(),
                        n => format!(" {n} sequências deixam o golpe ativo no frame em que ele levanta."),
                    }}
                </p>
                {(total > 0).then(|| view! {
                    <div class="lab__scroll" tabindex="0" role="region" aria-label="Sequências de okizeme">
                        <table class="moves lab__table">
                            <thead>
                                <tr>
                                    <th scope="col">"Primeiro"</th>
                                    <th scope="col">"Depois"</th>
                                    <th scope="col">"Se ele defender"</th>
                                    <th scope="col">"Pega no"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {found
                                    .into_iter()
                                    .take(shown)
                                    .map(|o| {
                                        let first = if o.fillers.is_empty() {
                                            "Aperte direto".to_owned()
                                        } else {
                                            o.fillers.iter().map(|f| f.label()).collect::<Vec<_>>().join(", depois ")
                                        };
                                        view! {
                                            <tr>
                                                <th scope="row">{first}</th>
                                                <td>{command(o.attack, modern)}</td>
                                                <td>{o.on_block.map(|b| format!("{b:+}").replace("+0", "0"))}</td>
                                                <td>{format!("{}º frame ativo", o.at)}</td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                })}
                {(shown < total).then(|| view! {
                    <button type="button" class="link lab__more" on:click=move |_| all.set(true)>
                        {format!("Mostrar as {total}")}
                    </button>
                })}
                <p class="lab__note">
                    "Quanto mais tarde o golpe pega, mais vantagem sobra: ela já está somada. A conta não vê a distância e supõe que cada aperto sai no primeiro frame. Agarrão fica de fora, porque o rival não pode ser agarrado assim que levanta."
                </p>
            }
        }}
    }
}

/// O que o golpe dele é para quem defendeu: ruim, neutro ou a sua vez.
fn tone(a: OnBlock) -> &'static str {
    match a {
        OnBlock::Plus => "bad",
        OnBlock::Safe => "warn",
        OnBlock::Punishable => "good",
    }
}

/// O sorteio começa num lugar diferente a cada vez.
fn dice() -> Dice {
    Dice::new((js_sys::Math::random() * f64::from(u32::MAX)) as u32)
}

/// Quiz de memória: mostra o golpe, a pessoa diz se ele é Plus, Safe ou Punível na defesa.
#[component]
fn FrameQuiz(me: RwSignal<String>) -> impl IntoView {
    let rival = RwSignal::new(String::new());
    let dice = StoredValue::new(dice());
    let draw = move |last: Option<FrameQuestion>| {
        let rival = rival.get_untracked();
        let mut d = dice.get_value();
        let q = frame_question(&mut d, Some(rival.as_str()).filter(|r| !r.is_empty()), last);
        dice.set_value(d);
        q
    };
    let question = RwSignal::new(draw(None));
    let answer = RwSignal::new(None::<OnBlock>);
    let (right, total, streak) = (RwSignal::new(0u32), RwSignal::new(0u32), RwSignal::new(0u32));
    let next_button = NodeRef::<Button>::new();
    let first_option = NodeRef::<Button>::new();

    let choose = move |a: OnBlock| {
        let Some(q) = question.get_untracked().filter(|_| answer.with_untracked(Option::is_none)) else { return };
        answer.set(Some(a));
        total.update(|n| *n += 1);
        if q.answer == a {
            right.update(|n| *n += 1);
            streak.update(|n| *n += 1);
        } else {
            streak.set(0);
        }
        // o foco segue para o próximo passo: dá para jogar só com Enter e as setas
        request_animation_frame(move || {
            if let Some(b) = next_button.try_get_untracked().flatten() {
                let _ = b.focus();
            }
        });
    };
    let next = move |_| {
        question.set(draw(question.get_untracked()));
        answer.set(None);
        request_animation_frame(move || {
            if let Some(b) = first_option.try_get_untracked().flatten() {
                let _ = b.focus();
            }
        });
    };
    let options = OnBlock::ALL
        .into_iter()
        .enumerate()
        .map(|(i, a)| {
            let state = move || {
                let (picked, q) = (answer.get()?, question.get()?);
                if q.answer == a { Some("certa") } else { (picked == a).then_some("errada") }
            };
            let own_ref = if i == 0 { first_option } else { NodeRef::new() };
            let button = view! {
                <button
                    type="button"
                    class="btn fquiz__option"
                    node_ref=own_ref
                    data-state=state
                    aria-disabled=move || answer.with(Option::is_some).to_string()
                    on:click=move |_| choose(a)
                >
                    <strong>{a.label()}</strong>
                    <span>{a.meaning()}</span>
                </button>
            };
            view! { <li>{button}</li> }
        })
        .collect_view();
    view! {
        <form class="filters" on:submit=|e| e.prevent_default()>
            <label>
                <span>"Golpes de quem"</span>
                <select class="fighters" on:change=move |e| {
                    rival.set(event_target_value(&e));
                    question.set(draw(None));
                    answer.set(None);
                }>
                    <option value="">"Elenco todo"</option>
                    <CharacterOptions characters=characters().iter().collect() selected=rival />
                </select>
            </label>
            <Pick label="Você joga de" value=me />
        </form>
        <div class="fquiz">
            <p class="fquiz__score" data-testid="placar">
                <RollingNumber value=right />
                {move || format!(" de {} certas", total.get())}
                {move || (streak.get() > 1).then(|| view! { <span class="fquiz__streak">{format!("{} seguidas", streak.get())}</span> })}
            </p>
            {move || question.get().map(|q| view! {
                <div class="fquiz__card" data-resposta=q.answer.label() style=format!("--fighter: {};", q.fighter.color)>
                    <Face id=q.fighter.id.clone() class="fquiz__face" />
                    <div>
                        <p class="fquiz__who">{format!("{} fez e você defendeu:", q.fighter.name)}</p>
                        <div class="fquiz__move">{command(q.mv, is_modern())}</div>
                        <p class="fquiz__name">{q.mv.name.clone()}</p>
                    </div>
                </div>
            })}
            <ul class="fquiz__options">{options}</ul>
            <div class="fquiz__after" role="status">
                {move || {
                    let (picked, q) = (answer.get()?, question.get()?);
                    let on_block = q.mv.on_block()?;
                    let who: &'static Character = get_character(&me.get())?;
                    let help = match q.answer {
                        OnBlock::Plus => "A vez é dele: defenda de novo ou use um golpe com invencibilidade.".to_owned(),
                        OnBlock::Safe if on_block == 0 => "Os dois ficam livres juntos: ganha o golpe mais rápido.".to_owned(),
                        OnBlock::Safe => "A vez é sua, mas ele se defende a tempo: comece a sua pressão.".to_owned(),
                        OnBlock::Punishable => {
                            let modern = is_modern();
                            let with: Vec<&str> = punishers(&who.id, on_block.unsigned_abs())
                                .into_iter()
                                .filter_map(|m| m.command(modern))
                                .take(4)
                                .collect();
                            format!("De {}, puna com {}.", who.name, with.join(", "))
                        }
                    };
                    Some(view! {
                        <p>
                            <strong>{if picked == q.answer { "Certo. " } else { "Não foi dessa vez. " }}</strong>
                            {format!("Na defesa ele fica em {}. ", q.mv.get(Field::Block))}
                            {help}
                        </p>
                    })
                }}
            </div>
            <button
                type="button"
                class="btn btn--primary"
                node_ref=next_button
                style:visibility=move || if answer.with(Option::is_some) { "visible" } else { "hidden" }
                on:click=next
            >
                "Próximo golpe"
            </button>
        </div>
    }
}
