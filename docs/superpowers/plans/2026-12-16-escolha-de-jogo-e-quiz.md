# Escolha de jogo e quiz de nível — plano de implementação

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Tela "Escolha seu jogo" (SF6 disponível, Tekken 8 e Guilty Gear -Strive- em breve) e quiz de 3 perguntas que define o nível e muda a recomendação do início.

**Architecture:** O núcleo (`sf6-core`) ganha o registro de jogos (`games.rs`), o quiz (`quiz.rs`), o nível no progresso e a escolha de lutadores por dificuldade. A interface (`sf6-ui`) ganha duas telas sem menu lateral (`PageId::Jogos`, `PageId::Quiz`), lê `hitconfirm:jogo` para decidir a tela inicial e usa o nível no Início e no menu.

**Tech Stack:** Rust (núcleo + Leptos 0.8 CSR), Trunk, Tauri 2, Playwright.

**Spec:** `docs/superpowers/specs/2026-12-16-escolha-de-jogo-e-quiz-design.md`

## Global Constraints

- Português do Brasil em todo texto da interface; tom do app (frases curtas, verbos diretos).
- Chaves salvas: `sf6guia:progress` e `sf6guia:bindings` não mudam; nova chave `hitconfirm:jogo` guarda o id do jogo.
- Progresso antigo (sem `level`) abre igual; `level` estragado vira "sem nível" sem descartar o resto.
- Nada de logo ou arte de Tekken ou Guilty Gear: só nome e cor nos cartões "em breve".
- O nível recomenda, não esconde: nenhuma tela além do Início muda por causa dele.
- "Pular" nunca apaga um nível já salvo.
- Sem menu lateral e sem atalhos 1–5 nas telas de escolha e de quiz.
- Visual Arena: botões `.btn` (placa diagonal), cartões com corte; contraste AA.
- Verificações antes de cada commit: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo clippy -p sf6-ui --target wasm32-unknown-unknown -- -D warnings`, `cargo test --workspace`, `npx playwright test --trace off --reporter=line`.
- Commits terminam com as linhas `Co-Authored-By` e `Claude-Session` da sessão.

## Review Focus

1. Quem já usa o app (progresso com combos aprendidos, sem `hitconfirm:jogo`) vê a escolha uma vez e chega ao Início com os combos aprendidos intactos — teste na Task 3.
2. `hitconfirm:jogo` com id desconhecido ou de jogo "em breve" (ex.: `tekken8`) volta para a tela de escolha em vez de abrir um jogo vazio — teste na Task 1.
3. Atalhos 1–5 apertados na escolha ou no quiz não pulam para outra tela — teste na Task 3 e na Task 4.
4. Refazer o quiz e apertar "Pular" mantém o nível antigo — teste na Task 5.
5. Cartão "em breve" não é botão, não recebe foco e clicar nele não muda nada — teste na Task 3.

---

### Task 1: Núcleo — jogos, quiz, nível no progresso e lutadores por dificuldade

**Files:**
- Create: `core/src/games.rs`, `core/src/quiz.rs`, `core/tests/games.rs`, `core/tests/quiz.rs`
- Modify: `core/src/lib.rs` (exportar módulos), `core/src/progress.rs`, `core/src/filters.rs`, `core/tests/progress.rs`, `core/tests/filters.rs`

**Interfaces:**
- Produces:
  - `games::GAME_KEY: &str = "hitconfirm:jogo"`
  - `games::Game { id: &'static str, name: &'static str, color: &'static str, available: bool }`
  - `games::GAMES: [Game; 3]` na ordem `sf6` "Street Fighter 6" (`#ff3d8b`, disponível), `tekken8` "Tekken 8" (`#f0a020`, em breve), `ggst` "Guilty Gear -Strive-" (`#d9342b`, em breve)
  - `games::load_game(raw: Option<&str>) -> Option<&'static Game>` — só devolve jogo existente **e** disponível (texto aparado)
  - `quiz::Level { Iniciante, Intermediario, Avancado }` (serde lowercase: `"iniciante"`, `"intermediario"`, `"avancado"`), com `label(self) -> &'static str` ("Iniciante", "Intermediário", "Avançado") e `difficulty(self) -> u8` (1, 2, 3)
  - `quiz::Question { text: &'static str, answers: [&'static str; 3] }` e `quiz::QUESTIONS: [Question; 3]` com os textos exatos do spec
  - `quiz::level_from_answers(answers: &[u8]) -> Level` (soma; 0–1 Iniciante, 2–4 Intermediário, 5+ Avançado; cada resposta limitada a 2)
  - `Progress.level: Option<Level>` (JSON `"level"`, omitido quando `None`) e `progress::with_level(p: &Progress, level: Level) -> Progress`
  - `filters::featured_for(difficulty: u8, n: usize) -> Vec<&'static Character>` — lutadores com combos, ordenados pela distância entre a dificuldade deles e a pedida (empate mantém a ordem do elenco), primeiros `n`

- [ ] **Step 1: Write the failing tests**

```rust
// core/tests/games.rs
#[test] fn chave_do_jogo() { assert_eq!(GAME_KEY, "hitconfirm:jogo"); }
#[test] fn sf6_e_o_unico_disponivel() {
    assert_eq!(GAMES.iter().map(|g| g.id).collect::<Vec<_>>(), ["sf6", "tekken8", "ggst"]);
    assert_eq!(GAMES.iter().filter(|g| g.available).map(|g| g.id).collect::<Vec<_>>(), ["sf6"]);
}
#[test] fn le_o_jogo_salvo() { assert_eq!(load_game(Some("sf6")).map(|g| g.id), Some("sf6")); }
#[test] fn jogo_em_breve_ou_desconhecido_vira_sem_escolha() {
    for raw in [None, Some(""), Some("tekken8"), Some("ggst"), Some("mk1"), Some("{}")] { assert!(load_game(raw).is_none(), "{raw:?}"); }
}
// core/tests/quiz.rs
#[test] fn tres_perguntas_com_tres_respostas() { assert_eq!(QUESTIONS.len(), 3); assert_eq!(QUESTIONS[0].text, "Há quanto tempo você joga jogos de luta?"); assert_eq!(QUESTIONS[2].answers, ["Não sei o que é", "Às vezes", "Sempre"]); }
#[test] fn faixas_do_nivel() {
    assert_eq!(level_from_answers(&[0, 0, 1]), Level::Iniciante);
    assert_eq!(level_from_answers(&[1, 1, 0]), Level::Intermediario);
    assert_eq!(level_from_answers(&[2, 1, 1]), Level::Intermediario);
    assert_eq!(level_from_answers(&[2, 2, 1]), Level::Avancado);
    assert_eq!(level_from_answers(&[9, 9, 9]), Level::Avancado);
}
#[test] fn nivel_tem_nome_e_dificuldade() { assert_eq!((Level::Intermediario.label(), Level::Avancado.difficulty()), ("Intermediário", 3)); }
// core/tests/progress.rs (novos)
#[test] fn progresso_antigo_abre_sem_nivel() // load_progress(r#"{"learned":["a"],"notation":"arrows"}"#).level == None, learned == ["a"]
#[test] fn le_e_grava_o_nivel() // with_level(&default, Level::Avancado) → save contém "\"level\":\"avancado\"" → load devolve Some(Avancado)
#[test] fn nivel_estragado_descarta_so_ele() // {"learned":["a"],"notation":"numpad","level":"mestre"} → level None, learned ["a"], notation Numpad
// core/tests/filters.rs (novo)
#[test] fn lutadores_para_cada_dificuldade() {
    let ids = |d| featured_for(d, 4).iter().map(|c| c.id.as_str()).collect::<Vec<_>>();
    assert_eq!(ids(1), ["ryu", "luke", "marisa", "cammy"]); // igual ao "Bons para começar" de hoje
    for d in 1..=3 { let l = featured_for(d, 4); assert_eq!(l.len(), 4); assert!(l.iter().all(|c| !c.combos.is_empty())); assert!(l.iter().any(|c| c.difficulty == d)); }
}
```

- [ ] **Step 2: Run to verify they fail**

Run: `cargo test -p sf6-core`
Expected: FAIL (módulos `games`/`quiz`, `with_level`, `featured_for` não existem)

- [ ] **Step 3: Implement** os itens de "Produces". `load_progress` lê `"level"` com `serde_json::from_value::<Level>` e usa `None` se falhar.

- [ ] **Step 4: Run to verify they pass**

Run: `cargo test -p sf6-core`
Expected: PASS (todos, incluindo os antigos)

- [ ] **Step 5: Commit** — `feat(core): jogos, quiz de nível e lutadores por dificuldade`

### Task 2: Testes de interface com jogo já escolhido

**Files:**
- Create: `tests/e2e/fixtures.ts`
- Modify: todos os `tests/e2e/*.spec.ts` (trocar `from '@playwright/test'` por `from './fixtures'`)

**Interfaces:**
- Produces: `tests/e2e/fixtures.ts` exporta `test` e `expect`; `test` registra `page.addInitScript` que grava `localStorage['hitconfirm:jogo'] = 'sf6'` **só se a chave não existir**. Testes da tela de escolha usam `test` de `@playwright/test` direto.

- [ ] **Step 1:** Criar o fixture e trocar os imports.
- [ ] **Step 2:** Run `npx playwright test --trace off --reporter=line` — Expected: os 73 continuam passando (o app ainda ignora a chave).
- [ ] **Step 3: Commit** — `test(e2e): testes começam com o jogo já escolhido`

### Task 3: Tela "Escolha seu jogo" e rota inicial

**Files:**
- Create: `ui/src/pages/games.rs`, `tests/e2e/jogos.spec.ts`
- Modify: `ui/src/pages/mod.rs`, `ui/src/state.rs`, `ui/src/app.rs`, `ui/styles.css`

**Interfaces:**
- Consumes: `games::{GAMES, GAME_KEY, load_game, Game}` (Task 1)
- Produces:
  - `PageId::Jogos` e `PageId::Quiz` (fora de `NAV_ITEMS`)
  - `AppState.game: RwSignal<Option<&'static Game>>`
  - `AppState::choose_game(&self, game: &'static Game)` — grava `GAME_KEY`, atualiza `game` e vai para `PageId::Quiz` se o progresso não tem nível, senão `PageId::Inicio`
  - `AppState::full_screen(&self) -> bool` — `true` em `Jogos` e `Quiz`
- Behavior: rota inicial = `Jogos` se `load_game(storage::get(GAME_KEY))` é `None`, senão `Inicio`. Em tela cheia o `<Sidebar/>` não aparece e o atalho de teclado 1–5 não faz nada. A tela tem `h1` "Escolha seu jogo", lista `ul.games` com `aria-label="Jogos"`; jogo disponível é `<button class="game">` com o nome; "em breve" é `<li class="game game--soon">` sem botão, com o texto "Em breve".

- [ ] **Step 1: Write the failing tests** (`tests/e2e/jogos.spec.ts`, usando `@playwright/test` direto)
  - `'primeira abertura mostra a escolha de jogo sem menu'`: goto `/` com storage vazio → heading "Escolha seu jogo" visível, `getByRole('navigation')` com contagem 0, `getByRole('list', { name: 'Jogos' }).getByRole('button')` tem 1 item com nome `/Street Fighter 6/`.
  - `'em breve não é clicável'`: textos "Tekken 8" e "Guilty Gear -Strive-" visíveis; `getByRole('button', { name: /Tekken/ })` contagem 0; clicar no texto "Tekken 8" mantém o heading "Escolha seu jogo".
  - `'atalhos não pulam a escolha'`: apertar `1` e `4` → heading "Escolha seu jogo" continua.
  - `'quem já usava chega ao início com o progresso'`: `addInitScript` grava `sf6guia:progress` = `{"learned":["ryu-confirmacao-leve"],"notation":"arrows"}`; escolhe SF6 → aparece o quiz (heading "Há quanto tempo você joga jogos de luta?"); clicar "Pular" → no Início o texto "1 de 59 combos aprendidos" (ou o contador equivalente da tela) aparece.
  - `'jogo salvo abre direto no início'`: `addInitScript` grava `hitconfirm:jogo`=`sf6` → heading do destaque "Treine o que importa." visível.
  - `'jogo em breve salvo volta para a escolha'`: `hitconfirm:jogo`=`tekken8` → heading "Escolha seu jogo".
- [ ] **Step 2:** Run `npx playwright test tests/e2e/jogos.spec.ts --trace off --reporter=line` — Expected: FAIL. (O teste do progresso precisa da Task 4 para o "Pular"; nesta task, o Quiz é uma tela provisória com o heading da 1ª pergunta e o botão "Pular" que vai para o Início.)
- [ ] **Step 3: Implement** a tela, a rota e o estado. Cartões no estilo `.feature__art` (corte diagonal, cor do jogo em `--accent`); o do SF6 usa `<Portrait id="ryu" class="game__portrait"/>`.
- [ ] **Step 4:** Run o spec e a suíte toda — Expected: PASS.
- [ ] **Step 5: Commit** — `feat(ui): tela para escolher o jogo de luta`

### Task 4: Quiz de nível

**Files:**
- Create: `ui/src/pages/quiz.rs`, `tests/e2e/quiz.spec.ts`
- Modify: `ui/src/state.rs`, `ui/src/app.rs`, `ui/styles.css`

**Interfaces:**
- Consumes: `quiz::{QUESTIONS, Level, level_from_answers}`, `progress::with_level` (Task 1); `PageId::Quiz` (Task 3)
- Produces: `AppState::set_level(&self, level: Level)`
- Behavior: uma pergunta por vez, com "Pergunta N de 3", `h1` com o texto da pergunta e as 3 respostas como `.btn` em coluna. Depois da 3ª: `h1` "Seu nível: {label}", uma frase curta e o botão primário "Começar", que grava o nível e vai ao Início. "Pular" (`.link`) em qualquer pergunta vai ao Início sem mexer no nível.

- [ ] **Step 1: Write the failing tests** (`tests/e2e/quiz.spec.ts`, com `./fixtures`)
  - `'responde e vê o nível'`: abrir o quiz pela escolha de jogo (`localStorage.removeItem('hitconfirm:jogo')`, recarregar, escolher SF6); responder "Alguns meses", "No treino", "Às vezes" → heading "Seu nível: Intermediário"; "Começar" → Início, e `JSON.parse(localStorage['sf6guia:progress']).level` é `"intermediario"`.
  - `'pular na primeira pergunta não grava nível'`: → Início com heading "Bons para começar"; `JSON.parse(localStorage['sf6guia:progress']).level` indefinido.
  - `'atalhos não saem do quiz'`: no quiz, apertar `2` → a pergunta continua na tela.
- [ ] **Step 2:** Run o spec — Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4:** Run o spec e a suíte — Expected: PASS.
- [ ] **Step 5: Commit** — `feat(ui): quiz de nível`

### Task 5: Início e menu usam jogo e nível

**Files:**
- Modify: `ui/src/pages/home.rs`, `ui/src/components/sidebar.rs`, `ui/styles.css`, `README.md`
- Test: `tests/e2e/quiz.spec.ts`, `tests/e2e/home.spec.ts`

**Interfaces:**
- Consumes: `filters::featured_for`, `Level::{label, difficulty}`, `AppState.game`, `PageId::{Jogos, Quiz}`
- Behavior:
  - Início: com nível, heading "Para o seu nível" e `featured_for(level.difficulty(), 4)`; sem nível, "Bons para começar" e `featured_for(1, 4)` (substitui `featured()`). O `aria-label` da lista acompanha o heading.
  - Menu: `brand__tag` = `"para {game.name}"`; no pé, acima do texto de referência: "Seu nível: {label}" + botão `.link` "Refazer quiz" (sem nível: só o botão "Fazer o quiz"), e botão `.link` "Trocar jogo" → `PageId::Jogos`.
  - README: seção curta sobre a escolha de jogo e o quiz.

- [ ] **Step 1: Write the failing tests**
  - `home.spec.ts`: `'avançado vê lutadores difíceis'`: progresso com `"level":"avancado"` → lista "Para o seu nível" tem 4 cartões e o primeiro é de um lutador de dificuldade 3 (ex.: nome `/Chun-Li|Jamie|JP/`).
  - `quiz.spec.ts`: `'refazer e pular mantém o nível'`: progresso com `"level":"avancado"`; "Refazer quiz" no menu → "Pular" → `level` continua `avancado`.
  - `quiz.spec.ts`: `'menu mostra o nível e troca de jogo'`: com nível intermediário, o menu mostra "Seu nível: Intermediário"; "Trocar jogo" abre "Escolha seu jogo"; escolher SF6 volta ao Início (já tem nível).
  - `home.spec.ts` existente `'a marca Hit Confirm aparece…'` continua; novo: `.brand__tag` tem texto "para Street Fighter 6".
- [ ] **Step 2:** Run — Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4:** Run todas as verificações de Global Constraints — Expected: tudo PASS.
- [ ] **Step 5: Commit** — `feat(ui): início e menu usam o jogo e o nível`
