use leptos::html::Main;
use leptos::prelude::*;
use sf6_core::data::{Character, Combo, Content, content_for};
use sf6_core::diary::Diary;
use sf6_core::filters::by_difficulty;
use sf6_core::games::{GAME_KEY, GAMES, Game};
use sf6_core::history::History;
use sf6_core::hud::HudPrefs;
use sf6_core::input::bindings::{Bindings, load_bindings_for};
use sf6_core::input::device::Device;
use sf6_core::input::layout::Layout;
use sf6_core::moves::has_frames;
use sf6_core::notation::Notation;
use sf6_core::own_combos::{OWN_KEY, OwnCombos, is_own};
use sf6_core::progress::{
    ControlMode, MAX_FAVORITES, NotationMode, Progress, start_for, toggle_favorite, toggle_learned,
    with_last_character, with_last_combo, with_level,
};
use sf6_core::quiz::Level;
use sf6_core::review::FightLog;
use sf6_core::session::Session;
use sf6_core::sheets::{Pair, SHEETS_KEY, Sheet, Sheets};
use sf6_core::version::Updates;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

use crate::components::toasts::Toasts;
use crate::storage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageId {
    Inicio,
    Controles,
    Personagens,
    Personagem,
    Combos,
    Treino,
    /// Tabela de frames, punição, okizeme e quiz. O alvo da rota é a aba.
    Frames,
    /// Ficha de matchup, sem lugar no menu. O alvo da rota é "meu-lutador/rival"; sem rival, a ficha geral.
    Fichas,
    /// Escolha do jogo de luta (tela cheia, sem menu).
    Jogos,
    /// Quiz de nível (tela cheia, sem menu).
    Quiz,
}

/// O armazenamento do navegador não aceitou.
const NO_ROOM: &str = "Não deu para guardar: o armazenamento do app está cheio ou bloqueado.";

/// Telas do menu, na ordem dos atalhos 1–6. A última só existe nos jogos com tabela de frames.
const NAV_ITEMS: [(PageId, &str); 6] = [
    (PageId::Inicio, "Início"),
    (PageId::Controles, "Controles"),
    (PageId::Personagens, "Personagens"),
    (PageId::Combos, "Combos"),
    (PageId::Treino, "Treino"),
    (PageId::Frames, "Frames"),
];

/// Filtros da lista de Combos, guardados enquanto o app está aberto; trocar de jogo os zera.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CombosView {
    pub character: String,
    pub difficulty: String,
    pub resource: String,
    pub situation: String,
    pub mechanic: String,
    pub only_pending: bool,
    pub only_mains: bool,
    pub query: String,
}

/// O que as listas lembram entre uma tela e outra (busca e rolagem), para "Voltar" cair onde estava.
/// Vale só enquanto o app está aberto e é zerado ao trocar de jogo.
#[derive(Clone, Debug, Default)]
pub struct ViewMemory {
    pub characters_query: String,
    spots: Vec<Spot>,
}

/// Onde a pessoa estava numa lista: a altura e o primeiro item à vista (`data-anchor`) com a distância
/// dele ao topo. Os cartões fora da tela têm altura estimada, então voltar pelo item acerta mais que a altura.
#[derive(Clone, Debug)]
struct Spot {
    page: PageId,
    y: i32,
    anchor: Option<(String, f64)>,
}

fn first_visible(main: &HtmlElement) -> Option<(String, f64)> {
    let top = main.get_bounding_client_rect().top();
    let list = main.query_selector_all("[data-anchor]").ok()?;
    (0..list.length()).filter_map(|i| list.item(i)?.dyn_into::<Element>().ok()).find_map(|el| {
        let r = el.get_bounding_client_rect();
        // o primeiro inteiro à vista: um cortado no topo pode estar quase saindo
        (r.top() >= top - 1.0).then(|| el.get_attribute("data-anchor").map(|id| (id, r.top() - top))).flatten()
    })
}

/// Quadros, no máximo, que a volta à lista fica corrigindo a posição (~0,5 s a 60 Hz).
const SETTLE_FRAMES: u8 = 30;

/// Volta a lista para o lugar guardado depois que a tela nova é desenhada. Os cartões fora da tela só
/// ganham a altura de verdade aos poucos, então a posição é corrigida a cada quadro até ficar parada por
/// três quadros seguidos; se a pessoa rolar nesse meio-tempo, a lista é dela.
fn settle(main: HtmlElement, spot: Spot) {
    fn step(main: HtmlElement, spot: Spot, left: u8, still: u8, last: Option<i32>) {
        request_animation_frame(move || {
            if last.is_some_and(|y| main.scroll_top() != y) {
                return;
            }
            let anchor = spot
                .anchor
                .as_ref()
                .and_then(|(id, off)| Some((main.query_selector(&format!("[data-anchor=\"{id}\"]")).ok()??, *off)));
            let target = match anchor {
                Some((el, off)) => {
                    let delta = el.get_bounding_client_rect().top() - main.get_bounding_client_rect().top() - off;
                    main.scroll_top() + delta.round() as i32
                }
                None => spot.y,
            };
            let moved = target != main.scroll_top();
            main.set_scroll_top(target);
            let still = if moved { 0 } else { still + 1 };
            if still < 3 && left > 1 {
                let y = main.scroll_top();
                step(main, spot, left - 1, still, Some(y));
            }
        });
    }
    step(main, spot, SETTLE_FRAMES, 0, None);
}

/// Telas de lista: voltam para a mesma altura em que a pessoa estava.
fn remembers_scroll(page: PageId) -> bool {
    matches!(page, PageId::Personagens | PageId::Combos)
}

/// `target` é o id do personagem (página do personagem/combos) ou do combo (treino).
pub type Route = (PageId, Option<String>);

/// De quem a tela está falando, para a gaveta de notas e legenda falar da mesma pessoa.
#[derive(Clone, Copy)]
pub struct InView {
    pub fighter: &'static Character,
    /// O combo que está no quadro do Treino, na notação do controle escolhido.
    pub input: Option<&'static str>,
}

/// A gaveta de notas e legenda, quando aberta.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawer {
    /// Aberta para escrever: o foco vai direto para o campo de notas.
    pub write: bool,
    /// O passo tracejado em que a pessoa clicou e por que o app não o confere.
    pub unread: Option<(String, &'static str)>,
}

/// A janela de diálogo aberta por cima da tela.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    /// A busca do Ctrl+K.
    Palette,
    Backup,
    /// O que o jogo já anunciou.
    Upcoming,
}

/// Uma luta gravada: durante a luta ela só cresce; depois, é o que a revisão mostra.
#[derive(Clone, Debug, PartialEq)]
pub struct Recording {
    pub combo_id: String,
    pub log: FightLog,
    pub session: Session,
}

/// Na janela compacta só cabe o Treino.
pub fn compact() -> bool {
    document().document_element().is_some_and(|root| root.class_list().contains("compact"))
}

/// O dia de hoje no fuso do computador, contado desde 01/01/1970.
pub fn today() -> i32 {
    let now = js_sys::Date::new_0();
    ((now.get_time() - now.get_timezone_offset() * 60_000.0) / 86_400_000.0).floor() as i32
}

/// A calibração salva de um jogo.
pub fn saved_keys(layout: Layout) -> Bindings {
    load_bindings_for(layout, storage::get(layout.bindings_key()).as_deref())
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub progress: RwSignal<Progress>,
    /// A calibração do jogo em uso; o modo Botões mostra os botões dela.
    pub keys: RwSignal<Bindings>,
    pub learned_set: Memo<std::collections::HashSet<String>>,
    pub route: RwSignal<Route>,
    /// Jogo escolhido; `None` até a pessoa passar pela tela de escolha.
    pub game: RwSignal<Option<&'static Game>>,
    pub main_ref: NodeRef<Main>,
    pub views: StoredValue<ViewMemory>,
    pub combos: RwSignal<CombosView>,
    pub in_view: RwSignal<Option<InView>>,
    pub overlay: RwSignal<Option<Overlay>>,
    /// Quem abriu a janela de diálogo, para o foco voltar para lá.
    pub opener: StoredValue<Option<HtmlElement>, LocalStorage>,
    pub drawer: RwSignal<Option<Drawer>>,
    pub toasts: Toasts,
    /// Janela compacta e "Desempenho máximo", que vale no app todo.
    pub hud: RwSignal<HudPrefs>,
    /// Os acertos de cada combo, por dia.
    pub history: RwSignal<History>,
    /// A última luta gravada, enquanto a pessoa não fecha a revisão. Sair do Treino não a perde.
    pub review: RwSignal<Option<Recording>>,
    pub diary: RwSignal<Diary>,
    /// Os combos que a pessoa escreveu.
    pub own: RwSignal<OwnCombos>,
    /// Fichas de matchup; `None` até alguma tela precisar delas.
    pub sheets: RwSignal<Option<Sheets>>,
    /// A última versão publicada que o app viu.
    pub updates: RwSignal<Updates>,
}

impl AppState {
    pub fn go(&self, page: PageId, target: Option<String>) {
        if page == PageId::Personagem
            && let Some(id) = &target
        {
            self.progress.update(|p| *p = with_last_character(p, id));
        }
        let from = self.route.with_untracked(|r| r.0);
        if matches!(page, PageId::Jogos | PageId::Quiz) {
            self.drawer.set(None);
        } else if page != from && self.drawer.with_untracked(Option::is_some) {
            // a explicação era de um passo que não está mais na tela
            self.drawer.set(Some(Drawer::default()));
        }
        let main: Option<HtmlElement> = self.main_ref.get_untracked();
        if let Some(main) = &main
            && remembers_scroll(from)
        {
            let spot = Spot { page: from, y: main.scroll_top(), anchor: first_visible(main) };
            self.views.update_value(|v| {
                v.spots.retain(|x| x.page != from);
                v.spots.push(spot);
            });
        }
        // de volta a uma lista: o lugar de antes; na mesma tela (clicar de novo no menu) ou em outra: o topo
        let back_to = (page != from && remembers_scroll(page) && target.is_none())
            .then(|| self.views.with_value(|v| v.spots.iter().find(|x| x.page == page).cloned()))
            .flatten();
        self.route.set((page, target));
        if let Some(main) = main {
            main.set_scroll_top(0);
            let _ = main.focus();
            if let Some(spot) = back_to {
                settle(main, spot);
            }
        }
    }

    pub fn open_overlay(&self, overlay: Overlay) {
        self.opener.set_value(document().active_element().and_then(|el| el.dyn_into().ok()));
        self.overlay.set(Some(overlay));
    }

    /// Fecha a janela de diálogo e devolve o foco a quem a abriu.
    pub fn close_overlay(&self) {
        // o foco não entra numa parte inerte, e o desenho só a libera depois
        if let Some(shell) = document().query_selector(".shell").ok().flatten() {
            let _ = shell.remove_attribute("inert");
        }
        self.overlay.set(None);
        if let Some(el) = self.opener.get_value().filter(|el| el.is_connected()) {
            let _ = el.focus();
        }
    }

    /// Abre a lista de Combos já filtrada, do topo.
    pub fn show_combos(&self, view: CombosView) {
        self.combos.set(view);
        self.views.update_value(|v| v.spots.retain(|x| x.page != PageId::Combos));
        self.go(PageId::Combos, None);
    }

    pub fn is_learned(&self, combo_id: &str) -> bool {
        self.learned_set.with(|set| set.contains(combo_id))
    }

    pub fn toggle(&self, combo_id: &str) {
        self.progress.update(|p| *p = toggle_learned(p, combo_id));
        let Some((fighter, combo)) = untrack(|| self.find_combo(combo_id)) else { return };
        let (now, done) = self.progress.with_untracked(|p| {
            let learned = |id: &str| p.learned.iter().any(|x| x == id);
            (learned(combo_id), fighter.combos.iter().filter(|c| learned(&c.id)).count())
        });
        let what = if now { "aprendido" } else { "voltou para os que faltam" };
        // os próprios não entram na conta do lutador
        let count = (!is_own(combo_id))
            .then(|| format!("{}: {done} de {} combos aprendidos", fighter.name, fighter.combos.len()));
        self.toasts.done(format!("{}: {what}", combo.name), count);
    }

    /// O combo e de quem ele é, do app ou escrito pela pessoa, no jogo em uso.
    pub fn find_combo(&self, id: &str) -> Option<(&'static Character, &'static Combo)> {
        let content = self.content();
        if is_own(id) {
            let game = self.current_game().id;
            return self.own.with(|own| {
                let (fighter, combo) = own.find(game, id)?;
                Some((content.get_character(fighter)?, combo))
            });
        }
        content.characters().iter().find_map(|c| Some((c, c.combos.iter().find(|x| x.id == id)?)))
    }

    /// O combo é de outro jogo?
    pub fn is_elsewhere(&self, id: &str) -> bool {
        let here = self.current_game().id;
        self.find_combo(id).is_none()
            && GAMES.iter().filter(|g| g.id != here).any(|g| {
                self.own.with(|own| own.find(g.id, id).is_some())
                    || content_for(g.id).characters().iter().any(|c| c.combos.iter().any(|x| x.id == id))
            })
    }

    /// Os combos que a pessoa escreveu para um lutador.
    pub fn own_combos_of(&self, fighter: &'static Character) -> Vec<&'static Combo> {
        self.own.with(|own| own.of(self.current_game().id, &fighter.id))
    }

    /// Os combos de um lutador: os do app e, depois, os da pessoa.
    pub fn combos_of(&self, fighter: &'static Character) -> Vec<&'static Combo> {
        fighter.combos.iter().chain(self.own_combos_of(fighter)).collect()
    }

    /// Muda os combos próprios e guarda. Sem espaço no armazenamento, nada muda.
    pub fn change_own<T>(&self, change: impl FnOnce(&mut OwnCombos) -> Result<T, String>) -> Result<T, String> {
        let mut own = self.own.get_untracked();
        let out = change(&mut own)?;
        if !storage::try_set(OWN_KEY, &own.save()) {
            return Err(NO_ROOM.to_owned());
        }
        self.own.set(own);
        Ok(out)
    }

    /// Lê as fichas guardadas, se nenhuma tela precisou delas ainda.
    pub fn load_sheets(&self) {
        if self.sheets.with_untracked(Option::is_none) {
            self.sheets.set(Some(Sheets::load(storage::get(SHEETS_KEY).as_deref())));
        }
    }

    pub fn sheet(&self, pair: &Pair) -> Sheet {
        self.sheets.with(|s| s.as_ref().map(|s| s.open(pair)).unwrap_or_default())
    }

    /// Os pares com ficha no jogo em uso, com os lutadores que ainda existem. Sem rival, a ficha geral.
    pub fn sheet_pairs(&self) -> Vec<(&'static Character, Option<&'static Character>)> {
        let content = self.content();
        let pairs = self.sheets.with(|s| s.as_ref().map(|s| s.pairs(self.current_game().id)).unwrap_or_default());
        pairs
            .iter()
            .filter_map(|p| {
                let rival = content.get_character(&p.rival);
                (p.rival.is_empty() || rival.is_some()).then_some((content.get_character(&p.me)?, rival))
            })
            .collect()
    }

    /// Muda uma ficha e guarda. Sem espaço, nada muda.
    pub fn change_sheet(&self, pair: &Pair, change: impl FnOnce(&mut Sheet)) -> Result<(), String> {
        self.load_sheets();
        let mut sheets = self.sheets.get_untracked().unwrap_or_default();
        let mut sheet = sheets.open(pair);
        change(&mut sheet);
        if !sheets.put(pair, sheet) {
            return Err("Você chegou ao limite de fichas. Apague uma que não usa.".to_owned());
        }
        if !storage::try_set(SHEETS_KEY, &sheets.save()) {
            return Err(NO_ROOM.to_owned());
        }
        self.sheets.set(Some(sheets));
        Ok(())
    }

    pub fn open_sheet(&self, me: &'static Character, rival: Option<&'static Character>) {
        let rival = rival.map_or("", |r| r.id.as_str());
        self.go(PageId::Fichas, Some(format!("{}/{rival}", me.id)));
    }

    /// Com quem a pessoa enfrenta este rival: o primeiro main, senão o lutador do último combo treinado ou o de uma
    /// ficha que ela já escreveu. A tela da ficha deixa trocar.
    pub fn me_against(&self, rival: &Character) -> &'static Character {
        let last = self.progress.with(|p| p.last_combo.clone()).and_then(|id| self.find_combo(&id)).map(|x| x.0);
        let written = self.sheet_pairs().into_iter().map(|x| x.0);
        let known = self.mains().into_iter().chain(last).chain(written).chain([self.my_fighter()]);
        let mut all = known.chain(self.content().characters());
        all.find(|c| c.id != rival.id).unwrap_or_else(|| self.my_fighter())
    }

    pub fn is_main(&self, character_id: &str) -> bool {
        self.progress.with(|p| p.favorites.iter().any(|x| x == character_id))
    }

    pub fn mains_full(&self) -> bool {
        self.progress.with(|p| p.favorites.len() >= MAX_FAVORITES)
    }

    pub fn toggle_main(&self, character_id: &str) {
        self.progress.update(|p| *p = toggle_favorite(p, character_id));
    }

    /// Mains deste jogo, na ordem em que foram marcados (ids de outro jogo ou que sumiram ficam de fora).
    pub fn mains(&self) -> Vec<&'static Character> {
        let content = self.content();
        self.progress.with(|p| p.favorites.iter().filter_map(|id| content.get_character(id)).collect())
    }

    /// Primeiro degrau do primeiro main com combos: onde o Treino abre quando ainda não há último combo.
    pub fn first_main_combo(&self) -> Option<String> {
        self.mains().into_iter().find(|c| !c.combos.is_empty()).map(|c| by_difficulty(&c.combos)[0].id.clone())
    }

    pub fn set_device(&self, device: Device) {
        self.progress.update(|p| p.device = Some(device));
    }

    pub fn set_notation(&self, notation: NotationMode) {
        self.progress.update(|p| p.notation = notation);
    }

    pub fn control_mode(&self) -> ControlMode {
        if self.current_game().has_modern { self.progress.with(|p| p.control_mode) } else { ControlMode::Classic }
    }

    pub fn set_control_mode(&self, mode: ControlMode) {
        self.progress.update(|p| p.control_mode = mode);
    }

    pub fn set_last_combo(&self, combo_id: &str) {
        if self.progress.with_untracked(|p| p.last_combo.as_deref() != Some(combo_id)) {
            self.progress.update(|p| *p = with_last_combo(p, combo_id));
        }
    }

    pub fn page(&self) -> PageId {
        self.route.with(|r| r.0)
    }

    pub fn set_level(&self, level: Level) {
        self.progress.update(|p| {
            let mut next = with_level(p, level);
            next.quiz_skipped = false;
            *p = next;
        });
    }

    pub fn skip_quiz(&self) {
        self.progress.update(|p| p.quiz_skipped = true);
    }

    pub fn note_for(&self, character_id: &str) -> String {
        self.progress.with(|p| p.notes.get(character_id).cloned().unwrap_or_default())
    }

    pub fn set_note(&self, character_id: &str, text: &str) {
        self.progress.update(|p| {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                p.notes.remove(character_id);
            } else {
                p.notes.insert(character_id.to_string(), text.to_string());
            }
        });
    }

    /// Jogo em uso; antes da escolha, o Street Fighter 6 (de onde vem o progresso de quem já usava o app).
    pub fn current_game(&self) -> &'static Game {
        self.game.get().unwrap_or(&GAMES[0])
    }

    /// Os botões e a leitura do jogo em uso.
    pub fn layout(&self) -> Layout {
        Layout::of(self.current_game().id)
    }

    pub fn content(&self) -> &'static Content {
        content_for(self.current_game().id)
    }

    pub fn notation(&self) -> &'static Notation {
        self.current_game().notation
    }

    /// Grava o jogo e segue para o quiz (primeira vez) ou direto para o início.
    /// O progresso do jogo novo entra antes do jogo, para o salvamento nunca gravar um na chave do outro.
    pub fn choose_game(&self, game: &'static Game) {
        storage::set(GAME_KEY, game.id);
        if self.game.get_untracked().unwrap_or(&GAMES[0]).id != game.id {
            self.views.set_value(ViewMemory::default());
            self.combos.set(CombosView::default());
        }
        if self.game.get_untracked().unwrap_or(&GAMES[0]).progress_key != game.progress_key {
            let next = self.progress.with_untracked(|p| start_for(storage::get(game.progress_key).as_deref(), p));
            self.progress.set(next);
        }
        self.keys.set(saved_keys(Layout::of(game.id)));
        self.game.set(Some(game));
        let next = if self.progress.with_untracked(|p| p.level.is_none() && !p.quiz_skipped) {
            PageId::Quiz
        } else {
            PageId::Inicio
        };
        self.go(next, None);
    }

    /// As telas do menu no jogo em uso.
    pub fn nav_items(&self) -> &'static [(PageId, &'static str)] {
        let all = if has_frames(self.current_game().id) { NAV_ITEMS.len() } else { NAV_ITEMS.len() - 1 };
        &NAV_ITEMS[..all]
    }

    /// Com que lutador a pessoa joga: o último aberto, senão o primeiro main, senão o primeiro da lista.
    pub fn my_fighter(&self) -> &'static Character {
        let content = self.content();
        self.progress
            .with(|p| p.last_character.as_deref().and_then(|id| content.get_character(id)))
            .or_else(|| self.mains().into_iter().next())
            .unwrap_or(&content.characters()[0])
    }

    /// Telas sem menu lateral e sem atalhos 1–6.
    pub fn full_screen(&self) -> bool {
        matches!(self.page(), PageId::Jogos | PageId::Quiz)
    }
}

pub fn use_app() -> AppState {
    expect_context::<AppState>()
}
