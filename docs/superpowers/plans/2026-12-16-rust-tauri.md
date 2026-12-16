# SF6 Guia em Rust Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Reescrever o SF6 Guia em Rust (núcleo + interface Leptos/WASM + casca Tauri 2) com o mesmo visual e comportamento, menor e mais leve.

**Architecture:** Workspace Cargo com três crates. `core` é Rust puro com toda a lógica e os dados. `ui` é Leptos CSR, que reaproveita o `styles.css` e gera o mesmo HTML de hoje. `src-tauri` é a casca com teclado global (rdev), controle (gilrs/XInput) e janela compacta. Os testes Playwright de navegador continuam valendo contra o build WASM.

**Tech Stack:** Rust 1.97, Leptos 0.8 (csr), Trunk 0.22, wasm-bindgen, Tauri 2, gilrs 0.11, rdev 0.5, serde/serde_json. Playwright 1.63 (ferramenta de teste) e tauri-driver (e2e desktop).

**Spec:** `docs/superpowers/specs/2026-12-16-rust-tauri-design.md`

## Global Constraints

- Mesmo HTML que a versão React: classes, papéis ARIA, rótulos, `data-testid`, `aria-pressed`, `aria-current`, `aria-keyshortcuts`.
- `styles.css` reaproveitado sem mudar o desenho. Só entram os `@font-face` das fontes locais.
- localStorage: as chaves `sf6guia:progress` e `sf6guia:bindings` ficam com o mesmo formato JSON.
- Ids de combo idênticos aos de hoje (`{personagem}-{slug(nome)}`), senão o progresso salvo se perde.
- Textos da interface idênticos (pt-BR).
- Nunca ler a memória do jogo. Sem arte da Capcom.
- Teclas para o leitor global: até 48, cada uma `^[A-Za-z0-9]{1,31}$`.
- Janela: 1280×800, mínimo 720×560. Compacta: 620×340, mínimo 360×220, sempre por cima.
- Nenhum timer rodando com o app parado fora de uma tentativa no Treino.

## Review Focus

- Progresso e calibração salvos pela versão antiga abrem intactos na nova, inclusive com campos extras ou estragados (mesmas regras de descarte de `loadProgress` e `loadBindings`).
- A busca de personagens ignora acentos, pontos, espaços e hífens como hoje ("ehonda" acha E. Honda, "agarrador" acha os agarradores).
- A hora das teclas do leitor global (`at`, em ms desde 1970) é convertida para a base de `performance.now()` antes de chegar ao juiz.
- Recarregar a página desliga o leitor global, o controle e a janela compacta.
- O mesmo controle visto pelo Rust (XInput) e pelo navegador não gera evento dobrado, e desconectar solta o que estava apertado.

---

### Task 1: Workspace e núcleo — notação, dados, filtros, progresso, keymap, validação

**Files:**
- Create: `Cargo.toml` (workspace), `core/Cargo.toml`, `core/src/{lib,notation,filters,progress,data,keymap,bridge,theme}.rs`, `core/data/{characters,devices}.json`, `scripts/export-data.ts` (descartável, removido na Task 5)
- Test: `core/tests/{notation,filters,progress,data,keymap,bridge,theme}.rs`

**Interfaces:**
- Produces:
  - `notation::{Token{kind: TokenKind, value: String, arrow: String}, TokenKind::{Dir,Button,Sep,Text}, tokenize(&str) -> Vec<Token>, to_arrows(&str) -> String}`
  - `data::{Character, Combo, Move, DeviceGuide, ControlType, GlossaryItem, Difficulty(u8), Resource, characters() -> &'static [Character], get_character(&str) -> Option<&'static Character>, all_combos() -> &'static [ComboWithCharacter], devices(), control_types(), glossary(), difficulty_label(u8), resource_label(Resource), slug(&str) -> String}`
  - `filters::{ComboFilter, filter_combos(&[ComboWithCharacter], &ComboFilter, &HashSet<String>) -> Vec<&ComboWithCharacter>}`
  - `progress::{Progress{learned, notation: NotationMode, last_character: Option<String>, last_combo: Option<String>}, NotationMode::{Arrows,Numpad}, PROGRESS_KEY, load_progress(Option<&str>) -> Progress, save_progress(&Progress) -> String, toggle_learned, with_last_character, with_last_combo}`
  - `keymap::dom_code(rdev_key_name: &str) -> Option<String>`
  - `bridge::valid_codes(&[String]) -> bool`
  - `theme` (só para teste): leitura dos tokens de cor de `ui/styles.css`.

- [ ] **Step 1:** Converter os dados com `npx tsx scripts/export-data.ts`. O script importa `src/data/characters` e `src/data/devices` e grava JSON com os ids já calculados.
- [ ] **Step 2:** Escrever os testes Rust portando, caso por caso, `notation.test.ts`, `filters.test.ts`, `progress.test.ts`, `data.test.ts`, `build.test.ts` e `keymap.test.ts`.
  - Os testes de `build.test.ts` viram: todo id de combo é `{personagem}-{slug(nome)}`; `slug("Confirmação leve") == "confirmacao-leve"`.
  - O keymap passa a usar os nomes do rdev: `KeyA→KeyA`, `Num1→Digit1`, `Kp1→Numpad1`, `Space→Space`, `ControlLeft→ControlLeft`, `Alt→AltLeft`, `AltGr→AltRight`, `F2→F2`, desconhecido → `None`.
  - `bridge`: 200 nomes → false; `"Key A\n"` → false; `["KeyA"]` → true.
  - Teste do tema portando `theme.test.ts`, lendo `ui/styles.css`, que é movido de `src/styles.css` por `git mv`.
  - Run: `cargo test -p sf6-core`. Expected: FAIL (módulos não existem).
- [ ] **Step 3:** Implementar os módulos.
  - A regex de `tokenize` é portada à mão (sem crate regex, para o WASM ficar pequeno), na mesma ordem de regras.
  - `load_progress` recebe o texto cru (ou `None`) e aplica as mesmas regras de descarte.
  - Run: `cargo test -p sf6-core`. Expected: PASS.
- [ ] **Step 4:** Commit `feat(rust): núcleo em Rust — notação, dados, filtros, progresso, keymap`.

### Task 2: Núcleo — leitor de inputs, juiz e ligações

**Files:**
- Create: `core/src/input/{mod,types,direction,recorder,combo,judge,bindings}.rs`
- Test: `core/tests/{input_direction,input_judge,input_bindings}.rs`

**Interfaces:**
- Consumes: `notation::tokenize`, `data::all_combos`.
- Produces:
  - `input::types::{Button(LP..HK), Dir, Control, InputEvent{t: f64, control, down}, Entry{t, dir: u8, press: Vec<Button>}}`
  - `direction::numpad(&HashSet<Dir>, facing_right) -> u8`
  - `recorder::Recorder{new(bool), set_facing, feed(&InputEvent), entries() -> &[Entry], reset}`
  - `combo::{Step{label, motion, buttons, verifiable}, parse_combo(&str) -> Vec<Step>}`
  - `judge::{StepStatus, StepVerdict{status, reason: Option<String>}, Verdict{steps, done, success, started_at: Option<f64>}, judge(&[Step], &[Entry], now: Option<f64>) -> Verdict, NEXT_HIT_MS, CHARGE_MS}`
  - `bindings::{Binding::{Key{code}, Pad{index}, Axis{axis, sign}}, Bindings (ordered map Control→Vec<Binding>), BINDINGS_KEY, CONTROLS, default_bindings(), load_bindings(Option<&str>), save_bindings(&Bindings) -> String, set_binding, controls_for_key, key_codes, PadSnapshot{buttons: Vec<bool>, axes: Vec<f64>}, merge_pads, pad_controls, diff_controls, binding_label, pad_capture}`
  - Os JSON de `Binding` e `Bindings` têm exatamente o formato TS: `{"kind":"key","code":"KeyU"}`, chaves `"up"`, `"LP"`, …

- [ ] **Step 1:** Portar caso por caso `input-direction.test.ts`, `input-judge.test.ts` e `input-bindings.test.ts`.
  - Mais um caso: um JSON de calibração salvo pela versão TS é lido igual.
  - Run: `cargo test -p sf6-core`. Expected: FAIL.
- [ ] **Step 2:** Implementar, mantendo as constantes: `SIMULTANEOUS_MS = 50`, `MAX_ENTRIES = 300`, `NEXT_HIT_MS = 900`, `CHARGE_MS = 600`, 150 ms por dígito, mínimo de 250 ms, giro de 600 ms, zona morta de 0,5.
  - Run: `cargo test -p sf6-core`. Expected: PASS.
- [ ] **Step 3:** Commit `feat(rust): leitor de inputs, juiz e calibração em Rust`.

### Task 3: Interface Leptos — casca, Início, Controles, Personagens, Combos

**Files:**
- Create: `ui/Cargo.toml`, `ui/index.html`, `ui/Trunk.toml`, `ui/src/{main,app,state,storage}.rs`, `ui/src/components/{sidebar,input_string,combo_row}.rs`, `ui/src/pages/{home,controls,characters,character_detail,combos,training(stub)}.rs`, `ui/assets/fonts/*` (woff2 + OFL)
- Modify: `playwright.config.ts` (webServer → `trunk build --release --config ui/Trunk.toml && python3 -m http.server 4173 -d ui/dist`), `.gitignore` (`target/`, `ui/dist/`)

**Interfaces:**
- Consumes: todo o `sf6-core` da Task 1.
- Produces: `state::{AppState (Copy, signals), PageId, NAV_ITEMS, use_app()}`; `components::input_string::InputString(input, large)`; a navegação `go(page, target)`.

- [ ] **Step 1:** Rodar os specs de tela que não dependem do Treino contra o novo servidor: `home`, `ui`, `characters-look`, `theme`, `buttons`, `usabilidade` (os testes sem Treino). Expected: FAIL (a interface não existe).
- [ ] **Step 2:** Implementar a casca e as páginas com o mesmo HTML.
  - Atalhos 1–5 com as mesmas exceções.
  - Foco em `<main>` ao trocar de tela.
  - O progresso salva a cada mudança.
  - Run: os specs acima. Expected: PASS, exceto os que entram no Treino.
- [ ] **Step 3:** Commit `feat(rust): interface Leptos — menu, início, controles, personagens e combos`.

### Task 4: Interface Leptos — Treino e entradas

**Files:**
- Create: `ui/src/input.rs` (equivalente de `useInputs`), `ui/src/bridge.rs` (`window.__TAURI__`: invoke, listen), `ui/src/components/input_log.rs`
- Modify: `ui/src/pages/training.rs`
- Test: todos os specs web (`tests/e2e/*.spec.ts` menos `electron.spec.ts`)

**Interfaces:**
- Consumes: `sf6_core::input::*`, `sf6_core::bindings::*`.
- Produces:
  - Comandos que a ponte chama: `keyboard_start{codes}`, `keyboard_stop`, `set_compact{on}`, `pads_start`, `pads_stop`.
  - Eventos que ouve: `keyboard:key{code, down, at}`, `pads{at, pads:[{name, buttons:[bool], axes:[f64]}]}`.
  - Tempo: `t = at - performance.timeOrigin`.

- [ ] **Step 1:** Rodar os specs `training`, `leveza`, `usabilidade` (com Treino). Expected: FAIL.
- [ ] **Step 2:** Implementar.
  - Teclado da janela: Tab/pointer para os botões, calibração, Esc cancela.
  - Controle do navegador: consulta rápida (4 ms) só com controle conectado, sonda de 1 s, `gamepadconnected`/`gamepaddisconnected`.
  - Pads da casca somados aos do navegador com `merge_pads`.
  - Relógio de 150 ms só durante a tentativa.
  - Contagem de seguidos, meta 10, janela compacta (classe `compact` em `<html>`), restaurar padrão.
  - Run: todos os specs web. Expected: PASS.
- [ ] **Step 3:** Commit `feat(rust): Treino em Rust — leitura, juiz, calibração e janela compacta`.

### Task 5: Casca Tauri, testes desktop, limpeza e empacotamento

**Files:**
- Create: `src-tauri/{Cargo.toml,build.rs,tauri.conf.json,capabilities/default.json,icons/*}`, `src-tauri/src/{main,lib,keyboard,pads,window}.rs`, `tests/desktop/desktop.mjs` (WebDriver contra tauri-driver)
- Delete: `src/`, `electron/`, `vite.config.ts`, `tsconfig.json`, `tests/*.test.ts`, `tests/e2e/electron.spec.ts`, `scripts/export-data.ts`, `index.html`
- Modify: `package.json` (só Playwright), `.github/workflows/build.yml` (cargo test + tauri build Windows)

**Interfaces:**
- Consumes: `sf6_core::{keymap::dom_code, bridge::valid_codes}`; os nomes de comandos e eventos da Task 4.
- Produces:
  - `window::CompactState` (lógica pura de entrar/sair guardando o tamanho);
  - `pads::{gilrs_button_index(gilrs::Button) -> Option<usize>, axis_index(gilrs::Axis) -> Option<(usize, f64 sign)>}`;
  - `keyboard::Filter{allowed, held}.accept(code, down) -> bool` (filtro de teclas e repetição).

- [ ] **Step 1:** Escrever testes de unidade da casca.
  - Filtro: tecla fora da lista é ignorada; repetição é ignorada; lista vazia ao parar.
  - Mapeamento gilrs → índice padrão: South=0, East=1, West=2, North=3, LB=4, RB=5, LT=6, RT=7, Select=8, Start=9, L3=10, R3=11, D-pad 12–15. Eixo Y invertido.
  - `CompactState`: entrar guarda o tamanho; sair restaura; entrar duas vezes não perde o tamanho original.
  - Escrever também `tests/desktop/desktop.mjs` com:
    - título "SF6 Guia" e menu visível;
    - a ponte existe (`__TAURI__`);
    - `set_compact(true)` deixa a janela menor que 700 de largura;
    - `keyboard_start` com 200 teclas → `ok:false`;
    - recarregar desliga a janela compacta;
    - o Treino mostra a fonte do teclado.
  - Run: `cargo test -p sf6-guia`. Expected: FAIL.
- [ ] **Step 2:** Implementar a casca.
  - rdev numa thread iniciada no primeiro `keyboard_start`, filtrando pelo `Filter`.
  - gilrs com `default-features = false, features = ["xinput"]` no Windows, em thread com `next_event_blocking` e parada por flag.
  - `on_page_load(Started)` desliga teclado, controle e janela compacta.
  - Capabilities só com os comandos do app e `core:event:default`.
  - Run: `cargo test -p sf6-guia`, então `cargo build -p sf6-guia --release --features tauri/custom-protocol`, então `xvfb-run -a node tests/desktop/desktop.mjs` com tauri-driver. Expected: PASS.
- [ ] **Step 3:** Remover a versão TS e Electron.
  - Atualizar `package.json` e o workflow.
  - Run: `cargo test --workspace`, `xvfb-run -a npx playwright test --trace off`, o teste desktop. Expected: tudo verde.
  - Medir o tamanho do binário e a RAM com o app parado, comparando com o Electron.
- [ ] **Step 4:** Commit `feat(rust): casca Tauri, testes desktop e remoção do Electron/React`.
