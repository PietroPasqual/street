use leptos::ev::{KeyboardEvent, MouseEvent};
use leptos::html::{Dialog, Div, Input};
use leptos::prelude::*;
use sf6_core::data::{Character, Combo, Move};
use sf6_core::games::{GAMES, Game};
use sf6_core::mechanics::{Mechanic, mechanics_for};
use sf6_core::moves::has_frames;
use sf6_core::palette::score_with_aliases;
use sf6_core::progress::{ControlMode, NotationMode};
use wasm_bindgen::JsCast;

use crate::bridge;
use crate::components::art::{Face, OFFICIAL_ART};
use crate::components::icon::{Icon, IconName};
use crate::components::input_string::InputString;
use crate::components::sidebar::icon_for;
use crate::pages::frame_lab::Tab;
use crate::state::{AppState, CombosView, Drawer, PageId, use_app};
use crate::update;

/// Ctrl+K (ou Cmd+K) abre a paleta.
pub fn opens_palette(e: &KeyboardEvent) -> bool {
    (e.ctrl_key() || e.meta_key()) && !e.alt_key() && !e.shift_key() && e.key().eq_ignore_ascii_case("k")
}

#[derive(Clone, Copy)]
enum Action {
    Fighter(&'static Character),
    Move(&'static Character, &'static Move),
    Mechanic(&'static Mechanic),
    /// Ficha de matchup: o meu lutador e o rival.
    Sheet(&'static Character, Option<&'static Character>),
    /// Um combo escrito pela pessoa: abre no Treino.
    Own(&'static Combo),
    Page(PageId),
    Frames(Tab),
    Game(&'static Game),
    Notation(NotationMode),
    Control(ControlMode),
    Calm(bool),
    /// As iniciais no lugar dos retratos oficiais.
    Monogram(bool),
    /// Liga ou desliga o aviso de versão nova.
    Updates(bool),
    Notes,
    /// Leva o que foi digitado para a busca da tela Combos.
    Search,
}

struct Entry {
    label: String,
    /// Outros nomes pelos quais a pessoa pode procurar.
    aliases: String,
    /// Em cinza, à direita.
    detail: String,
    action: Action,
}

struct Group {
    title: &'static str,
    entries: Vec<Entry>,
    /// Quantos aparecem antes de digitar.
    at_rest: usize,
    /// Quantos cabem no resultado de uma busca.
    max: usize,
    /// A partir de quantas letras digitadas o grupo entra na busca.
    min_letters: usize,
}

fn entry(label: impl Into<String>, aliases: impl Into<String>, detail: impl Into<String>, action: Action) -> Entry {
    Entry { label: label.into(), aliases: aliases.into(), detail: detail.into(), action }
}

fn notation_name(mode: NotationMode) -> &'static str {
    match mode {
        NotationMode::Arrows => "setas",
        NotationMode::Numpad => "números",
        NotationMode::Buttons => "botões",
    }
}

/// Tudo o que a paleta alcança no jogo em uso, com quem a pessoa usa mais em primeiro lugar.
fn groups(s: AppState) -> Vec<Group> {
    let (game, content) = (s.current_game(), s.content());
    let (last, notation) = s.progress.with(|p| (p.last_character.clone(), p.notation));

    let mut fighters: Vec<&'static Character> = Vec::new();
    let own = last.and_then(|id| content.get_character(&id)).into_iter().chain(s.mains());
    let mut at_rest = 0;
    for (i, c) in own.map(|c| (true, c)).chain(content.characters().iter().map(|c| (false, c))) {
        if !fighters.iter().any(|x| x.id == c.id) {
            fighters.push(c);
            at_rest += usize::from(i);
        }
    }

    let combos = content.all_combos();
    let mechanics = mechanics_for(game.id).iter().map(|m| {
        let count = combos.iter().filter(|c| m.matches(&c.combo)).count();
        entry(m.label, m.aliases, format!("{count} combos"), Action::Mechanic(m))
    });

    let mut settings: Vec<Entry> = [
        (NotationMode::Arrows, "setas numpad notação"),
        (NotationMode::Numpad, "números numpad notação"),
        (NotationMode::Buttons, "botões notação siglas xbox playstation teclado"),
    ]
    .into_iter()
    .filter(|(mode, _)| *mode != notation)
    .map(|(mode, aliases)| {
        entry(format!("Mostrar comandos em {}", notation_name(mode)), aliases, "", Action::Notation(mode))
    })
    .collect();
    if game.has_modern {
        let (mode, name) = match s.control_mode() {
            ControlMode::Classic => (ControlMode::Modern, game.modern_label),
            ControlMode::Modern => (ControlMode::Classic, "Clássico"),
        };
        let aliases = format!("clássico {} esquema", game.modern_label);
        settings.push(entry(format!("Combos no controle {name}"), aliases, "", Action::Control(mode)));
    }
    let calm = s.hud.with(|h| h.calm);
    let verb = if calm { "Desligar" } else { "Ligar" };
    settings.push(entry(
        format!("{verb} Desempenho máximo"),
        "efeitos animações brilho fps placa de vídeo",
        "",
        Action::Calm(!calm),
    ));
    if OFFICIAL_ART {
        let plain = s.hud.with(|h| h.monogram);
        let label = if plain { "Mostrar os retratos dos lutadores" } else { "Mostrar iniciais no lugar dos retratos" };
        let aliases = "arte oficial imagem foto monograma rosto";
        settings.push(entry(label, aliases, "", Action::Monogram(!plain)));
    }
    if bridge::available() {
        let on = s.updates.with(|u| !u.off);
        let verb = if on { "Desligar" } else { "Ligar" };
        let aliases = "atualização atualizar update internet";
        settings.push(entry(format!("{verb} aviso de versão nova"), aliases, "", Action::Updates(!on)));
    }
    settings.push(entry("Abrir notas e legenda", "anotações glossário notação tracejado ajuda", "", Action::Notes));

    // os golpes-chave repetem alguns dos especiais: cada golpe aparece uma vez
    let moves = content.characters().iter().flat_map(|c| {
        let mut own: Vec<&'static Move> = Vec::new();
        for mv in c.key_moves.iter().chain(&c.specials).chain(&c.supers) {
            if !own.iter().any(|x| (&x.name, &x.input) == (&mv.name, &mv.input)) {
                own.push(mv);
            }
        }
        own.into_iter().map(move |mv| entry(mv.name.clone(), c.name.clone(), c.name.clone(), Action::Move(c, mv)))
    });
    let games = GAMES
        .iter()
        .filter(|g| g.available && g.id != game.id)
        .map(|g| entry(format!("Trocar para {}", g.name), format!("{} jogo", g.short), "", Action::Game(g)));

    // as fichas que já existem primeiro, depois um "contra" para cada rival
    s.load_sheets();
    let sheet_entry = |me: &'static Character, rival: Option<&'static Character>| {
        let label = rival.map_or_else(|| format!("Ficha de {}", me.name), |r| format!("Contra {}", r.name));
        let aliases = format!("ficha matchup vs {}", rival.map_or("", |r| r.name.as_str()));
        entry(label, aliases, format!("com {}", me.name), Action::Sheet(me, rival))
    };
    let known = s.sheet_pairs();
    let mut sheets: Vec<Entry> = known.iter().map(|&(me, rival)| sheet_entry(me, rival)).collect();
    sheets.extend(content.characters().iter().filter_map(|rival| {
        let me = s.me_against(rival);
        let listed = known.iter().any(|(a, b)| a.id == me.id && b.is_some_and(|b| b.id == rival.id));
        (!listed).then(|| sheet_entry(me, Some(rival)))
    }));
    let own = s.own.with(|own| {
        let of = |(who, combo): (&str, &'static Combo)| {
            let who = content.get_character(who)?.name.clone();
            Some(entry(combo.name.clone(), who.clone(), who, Action::Own(combo)))
        };
        own.in_game(game.id).into_iter().filter_map(of).collect::<Vec<_>>()
    });

    let group = |title, entries: Vec<Entry>, at_rest: usize, max, min_letters| Group {
        title,
        at_rest: at_rest.min(entries.len()),
        entries,
        max,
        min_letters,
    };
    let mut screens: Vec<Entry> =
        s.nav_items().iter().map(|&(page, label)| entry(label, "ir tela", "", Action::Page(page))).collect();
    screens.push(entry("Fichas de matchup", "ir tela rival contra lembretes", "", Action::Page(PageId::Fichas)));
    if has_frames(game.id) {
        screens.extend(Tab::ALL.map(|t| entry(t.title(), t.aliases(), "", Action::Frames(t))));
    }
    vec![
        group(
            "Lutadores",
            fighters
                .into_iter()
                .map(|c| entry(c.name.clone(), c.archetype.clone(), c.archetype.clone(), Action::Fighter(c)))
                .collect(),
            at_rest,
            8,
            1,
        ),
        group("Combos por mecânica", mechanics.collect(), 9, 9, 1),
        group("Meus combos", own, 0, 5, 1),
        group("Golpes", moves.collect(), 0, 6, 2),
        group("Fichas de matchup", sheets, 0, 4, 2),
        group("Ajustes", settings, 9, 9, 1),
        group("Telas", screens, 11, 11, 1),
        group("Jogos", games.collect(), 9, 9, 1),
    ]
}

/// Leva até o golpe na página do lutador e deixa a linha dele marcada.
fn reveal_move(name: &'static str) {
    request_animation_frame(move || {
        let Ok(rows) = document().query_selector_all("[data-move]") else { return };
        let rows = (0..rows.length()).filter_map(|i| rows.item(i)?.dyn_into::<web_sys::Element>().ok());
        let mut found = false;
        for row in rows {
            let here = !found && row.get_attribute("data-move").as_deref() == Some(name);
            let _ = row.toggle_attribute_with_force("data-found", here);
            if here {
                found = true;
                let options = web_sys::ScrollIntoViewOptions::new();
                options.set_block(web_sys::ScrollLogicalPosition::Center);
                row.scroll_into_view_with_scroll_into_view_options(&options);
            }
        }
    });
}

fn perform(s: AppState, action: Action, typed: String) {
    match action {
        Action::Fighter(c) => s.go(PageId::Personagem, Some(c.id.clone())),
        Action::Move(c, mv) => {
            s.go(PageId::Personagem, Some(c.id.clone()));
            reveal_move(&mv.name);
        }
        Action::Mechanic(m) => {
            // na própria tela de Combos, a mecânica se soma aos filtros que já estão à vista
            let here = s.route.with_untracked(|r| r.0) == PageId::Combos;
            let base = if here { s.combos.get_untracked() } else { CombosView::default() };
            s.show_combos(CombosView { mechanic: m.id.to_owned(), ..base });
        }
        Action::Search => s.show_combos(CombosView { query: typed, ..CombosView::default() }),
        Action::Page(page) => s.go(page, None),
        Action::Sheet(me, rival) => s.open_sheet(me, rival),
        Action::Own(combo) => s.go(PageId::Treino, Some(combo.id.clone())),
        Action::Frames(tab) => s.go(PageId::Frames, Some(tab.id().to_owned())),
        Action::Game(game) => s.choose_game(game),
        Action::Notation(mode) => {
            s.set_notation(mode);
            s.toasts.done(format!("Comandos em {}", notation_name(mode)), None);
        }
        Action::Control(mode) => {
            s.set_control_mode(mode);
            let game = s.game.get_untracked().unwrap_or(&GAMES[0]);
            let name = if mode == ControlMode::Modern { game.modern_label } else { "Clássico" };
            s.toasts.done(format!("Combos no controle {name}"), None);
        }
        Action::Calm(on) => {
            s.hud.update(|h| h.calm = on);
            let state = if on { "ligado: sem brilho e sem movimento" } else { "desligado" };
            s.toasts.done(format!("Desempenho máximo {state}"), None);
        }
        Action::Monogram(on) => {
            s.hud.update(|h| h.monogram = on);
            s.toasts.done(if on { "Iniciais no lugar dos retratos" } else { "Retratos de volta" }, None);
        }
        Action::Updates(on) => {
            update::turn(s, on);
            let state = if on { "ligado: uma consulta por dia" } else { "desligado: o app não usa a internet" };
            s.toasts.done(format!("Aviso de versão nova {state}"), None);
        }
        Action::Notes => s.drawer.set(Some(Drawer::default())),
    }
}

/// Busca única do app: lutadores, golpes, combos por mecânica, telas e ajustes, sem tirar a mão do teclado.
/// Vive num `<dialog>` modal: o navegador prende o foco nela, fecha com Esc e devolve o foco a quem o tinha.
#[component]
pub fn CommandPalette() -> impl IntoView {
    let s = use_app();
    let dialog = NodeRef::<Dialog>::new();
    let field = NodeRef::<Input>::new();
    let list = NodeRef::<Div>::new();
    let groups = StoredValue::new(untrack(|| groups(s)));
    let query = RwSignal::new(String::new());
    let active = RwSignal::new(0usize);

    Effect::new(move |_| {
        if let Some(d) = dialog.get() {
            let _ = d.show_modal();
        }
        if let Some(f) = field.get() {
            let _ = f.focus();
        }
    });

    // grupos com resultado, do que combina melhor para o pior; empate fica na ordem de sempre
    let found = Memo::new(move |_| {
        let q = query.get();
        let q = q.trim();
        let letters = q.chars().count();
        groups.with_value(|groups| {
            let mut hits: Vec<(u32, usize, Vec<usize>)> = groups
                .iter()
                .enumerate()
                .filter_map(|(g, group)| {
                    if letters == 0 {
                        return (group.at_rest > 0).then(|| (0, g, (0..group.at_rest).collect()));
                    }
                    if letters < group.min_letters {
                        return None;
                    }
                    let mut best: Vec<(u32, usize)> = group
                        .entries
                        .iter()
                        .enumerate()
                        .filter_map(|(i, e)| Some((score_with_aliases(q, &e.label, &e.aliases)?, i)))
                        .collect();
                    best.sort_by_key(|hit| hit.0);
                    best.truncate(group.max);
                    let score = best.first()?.0;
                    Some((score, g, best.into_iter().map(|hit| hit.1).collect()))
                })
                .collect();
            hits.sort_by_key(|h| (h.0, h.1));
            hits.into_iter().map(|(_, g, entries)| (g, entries)).collect::<Vec<_>>()
        })
    });
    let searching = move || !query.with(|q| q.trim().is_empty());
    let count = move || found.with(|f| f.iter().map(|(_, e)| e.len()).sum::<usize>()) + usize::from(searching());

    let close = move || {
        if let Some(d) = dialog.get_untracked() {
            d.close();
        }
    };
    // fecha antes de agir: o diálogo devolve o foco, e só depois a ação o leva para onde precisa
    let run = move |index: usize| {
        let action = untrack(|| {
            found
                .with(|f| f.iter().flat_map(|(g, entries)| entries.iter().map(|&i| (*g, i))).nth(index))
                .map(|(g, i)| groups.with_value(|groups| groups[g].entries[i].action))
                .or_else(|| searching().then_some(Action::Search))
        });
        if let Some(action) = action {
            close();
            perform(s, action, query.get_untracked().trim().to_owned());
        }
    };
    let on_key = move |e: KeyboardEvent| {
        if opens_palette(&e) {
            e.prevent_default();
            close();
            return;
        }
        let total = untrack(count).max(1);
        match e.key().as_str() {
            "ArrowDown" => active.update(|i| *i = (*i + 1) % total),
            "ArrowUp" => active.update(|i| *i = (*i + total - 1) % total),
            "Enter" => run(active.get_untracked()),
            _ => return,
        }
        e.prevent_default();
        let options = web_sys::ScrollIntoViewOptions::new();
        options.set_block(web_sys::ScrollLogicalPosition::Nearest);
        if let Some(item) = document().get_element_by_id(&format!("paleta-{}", active.get_untracked())) {
            item.scroll_into_view_with_scroll_into_view_options(&options);
        }
    };
    let on_backdrop = move |e: MouseEvent| {
        let outside = dialog.get_untracked().is_some_and(|d| {
            e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).is_some_and(|t| t.is_same_node(Some(&d)))
        });
        if outside {
            close();
        }
    };

    let option = move |index: usize, icon: AnyView, label: String, side: AnyView| {
        view! {
            <div
                id=format!("paleta-{index}")
                class="palette__item"
                role="option"
                aria-selected=move || (active.get() == index).to_string()
                // só quando o ponteiro anda: a lista que rola embaixo dele não rouba a escolha do teclado
                on:pointermove=move |_| {
                    if active.get_untracked() != index {
                        active.set(index);
                    }
                }
                on:click=move |_| run(index)
            >
                {icon}
                <span class="palette__label">{label}</span>
                {side}
            </div>
        }
    };
    let item = move |index: usize, e: &Entry| {
        let face = |c: &'static Character| view! { <Face id=c.id.clone() class="palette__face" /> }.into_any();
        let icon = |name| view! { <Icon name=name /> }.into_any();
        let icon = match e.action {
            Action::Fighter(c) | Action::Move(c, _) => face(c),
            Action::Mechanic(_) | Action::Own(_) => icon(IconName::Combos),
            Action::Sheet(me, rival) => face(rival.unwrap_or(me)),
            Action::Page(page) => icon(icon_for(page)),
            Action::Frames(_) => icon(icon_for(PageId::Frames)),
            Action::Game(_) => icon(IconName::Pad),
            Action::Notes => icon(IconName::Note),
            Action::Notation(_) | Action::Control(_) | Action::Calm(_) | Action::Monogram(_) | Action::Updates(_) => {
                icon(IconName::Swap)
            }
            Action::Search => icon(IconName::Search),
        };
        let command = match e.action {
            Action::Move(_, mv) => Some(view! { <InputString input=mv.input.clone() /> }),
            _ => None,
        };
        let detail = (!e.detail.is_empty()).then(|| view! { <span class="palette__detail">{e.detail.clone()}</span> });
        option(index, icon, e.label.clone(), (detail, command).into_any())
    };

    view! {
        <dialog
            class="palette"
            node_ref=dialog
            aria-label="Buscar em tudo"
            on:close=move |_| s.palette.set(false)
            on:click=on_backdrop
        >
            <div class="palette__box" on:keydown=on_key>
                <label class="palette__field">
                    <Icon name=IconName::Search />
                    <input
                        node_ref=field
                        type="text"
                        role="combobox"
                        aria-label="Buscar em tudo"
                        aria-autocomplete="list"
                        aria-expanded="true"
                        aria-controls="paleta-lista"
                        aria-activedescendant=move || format!("paleta-{}", active.get())
                        placeholder="Lutador, golpe, mecânica ou ajuste"
                        autocomplete="off"
                        spellcheck="false"
                        on:input=move |e| {
                            query.set(event_target_value(&e));
                            active.set(0);
                            if let Some(list) = list.get_untracked() {
                                list.set_scroll_top(0);
                            }
                        }
                    />
                </label>
                <div id="paleta-lista" class="palette__list" role="listbox" aria-label="Resultados" node_ref=list>
                    {move || {
                        let mut index = 0;
                        found
                            .get()
                            .into_iter()
                            .map(|(g, entries)| {
                                let title_id = format!("paleta-grupo-{g}");
                                groups.with_value(|groups| {
                                    let rows = entries
                                        .into_iter()
                                        .map(|i| {
                                            index += 1;
                                            item(index - 1, &groups[g].entries[i])
                                        })
                                        .collect_view();
                                    view! {
                                        <div class="palette__group" role="group" aria-labelledby=title_id.clone()>
                                            <p class="palette__title" id=title_id.clone()>{groups[g].title}</p>
                                            {rows}
                                        </div>
                                    }
                                })
                            })
                            .collect_view()
                    }}
                    {move || {
                        searching().then(|| {
                            let q = query.with(|q| q.trim().to_owned());
                            let none = found.with(Vec::is_empty);
                            let e = entry(format!("Procurar “{q}” na lista de combos"), "", "", Action::Search);
                            view! {
                                <div class="palette__group">
                                    {none.then(|| view! {
                                        <p class="palette__none">
                                            {format!("Nada com esse nome em {}.", s.current_game().name)}
                                        </p>
                                    })}
                                    {item(count() - 1, &e)}
                                </div>
                            }
                        })
                    }}
                </div>
                <p class="palette__keys" aria-hidden="true">
                    <span><kbd>"↑"</kbd><kbd>"↓"</kbd>" escolhe"</span>
                    <span><kbd>"Enter"</kbd>" abre"</span>
                    <span><kbd>"Esc"</kbd>" fecha"</span>
                </p>
            </div>
        </dialog>
    }
}
