# Guilty Gear -Strive- (rodada 1) — plano de implementação

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** O Strive abre na escolha de jogo com elenco, combos, controles, nível e notação próprios; o Treino do Strive só mostra o combo.

**Architecture:** O núcleo ganha um pacote de conteúdo por jogo (`data::content_for(game_id)`), regras de notação por jogo (`notation::Notation`) e campos de texto/recursos no `Game`. A interface pede tudo ao jogo atual (`AppState::content()`, `AppState::notation()`), guarda o progresso na chave do jogo e lê a arte de `art/<jogo>/`. O conteúdo do Strive é extraído da Dustloop por um script de apoio (fora do repositório) e reescrito à mão em português.

**Tech Stack:** Rust (núcleo + Leptos 0.8 CSR), Trunk, Tauri 2, Playwright; Python + `cwebp`/Pillow só para baixar e converter a arte.

**Spec:** `docs/superpowers/specs/2026-12-17-guilty-gear-strive-design.md`

## Global Constraints

- Português do Brasil em todo texto da interface e do conteúdo; tom do app (frases curtas, verbos diretos).
- SF6 intacto: `sf6guia:progress`, `sf6guia:bindings`, `hitconfirm:jogo` e todo comportamento do SF6 continuam iguais.
- Progresso do Strive em `hitconfirm:progress:ggst`; um jogo nunca grava na chave do outro.
- Nenhum combo inventado: todo combo do Strive vem de uma `GGST-ComboTableRow` da Dustloop; combos com Burst (WA, BRC) ficam fora.
- Arte do Strive: retrato ≤520 px q70 (≤160 KB), rosto 160 px q82 (≤16 KB), WebP; crédito © ARC SYSTEM WORKS no README.
- Visual Arena; contraste AA; nenhuma página rola além do conteúdo.
- Verificações antes de cada commit: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo clippy -p sf6-ui --target wasm32-unknown-unknown -- -D warnings`, `cargo test --workspace`, `npx playwright test --trace off --reporter=line`.
- Commits terminam com as linhas `Co-Authored-By` e `Claude-Session` da sessão.

## Review Focus

1. Trocar de jogo e voltar nunca grava o progresso de um jogo na chave do outro (combos aprendidos do SF6 intactos depois de usar o Strive e recarregar) — teste na Task 2.
2. `lastCharacter`/`lastCombo` salvos que não existem no jogo atual não quebram o Início nem o Treino (somem em silêncio) — teste na Task 2.
3. Todo comando do Strive (combos, especiais, golpes-chave) vira só direções, botões, separadores e prefixos conhecidos — nenhuma letra maiúscula solta como texto — teste na Task 1 (regra) e nas Tasks 3–5 (dados).
4. No Treino do Strive não aparece calibração nem leitura de controle, e nada do SF6 (atalhos F2/F4) — teste na Task 2.
5. Quem escolheu "Números" no SF6 abre o Strive pela primeira vez em números — teste na Task 2.

---

### Task 1: Núcleo — conteúdo, notação e textos por jogo

**Files:**
- Move: `core/data/characters.json` → `core/data/sf6/characters.json`; `core/data/devices.json` → `core/data/sf6/devices.json`
- Create: `core/data/ggst/characters.json` (só o Sol Badguy, conteúdo completo, para a interface ter com o que trabalhar), `core/data/ggst/devices.json` (guias completos: teclado, controle/arcade stick, hitbox; `controlTypes: []`; glossário do Strive)
- Modify: `core/src/data.rs`, `core/src/notation.rs`, `core/src/games.rs`, `core/src/progress.rs`
- Test: `core/tests/notation.rs`, `core/tests/data.rs`, `core/tests/games.rs`, `core/tests/progress.rs`

**Interfaces:**
- Produces:
  - `data::Resource::Tension` (id `"tension"`, rótulo `"Tensão"`); `Resource::ALL` passa a ter 4.
  - `data::Content` público com `characters(&self) -> &[Character]`, `get_character(&self, id: &str) -> Option<&Character>`, `all_combos(&self) -> &[ComboWithCharacter]`, `devices()`, `control_types()`, `glossary()`.
  - `data::content_for(game_id: &str) -> &'static Content` (`"ggst"` → Strive; qualquer outro → SF6). As funções livres atuais (`characters()`, `get_character()`, …) continuam e são o SF6.
  - `notation::Notation { buttons: &'static [&'static str], mechanics: &'static [&'static str] }`, `notation::SF6`, `notation::GGST`, `notation::tokenize_with(input: &str, n: &Notation) -> Vec<Token>`, `notation::to_arrows_with(input, n)`; `tokenize`/`to_arrows` = SF6.
    - GGST: botões `P K S H D`; mecânicas/prefixos como texto: `YRC PRC RRC BRC RC FD WA DS IAD hjc jc j. c. f. dl. dc`.
  - `games::Game` ganha `cover: &'static str` (`"ryu"`/`"sol"`/`""`), `progress_key: &'static str` (`"sf6guia:progress"`/`"hitconfirm:progress:ggst"`/`""`), `reference: &'static str` (`"Street Fighter 6, Temporada 3"`/`"Guilty Gear -Strive-, versão 2.0"`), `supers_title` (`"Super Arts"`/`"Overdrives"`), `specials_suffix` (`" no controle Clássico"`/`""`), `resources: &'static [Resource]` (SF6 `[Nenhum, Drive, Super]`, GGST `[Nenhum, Tension]`), `notation: &'static Notation`, `reads_inputs: bool` (SF6 `true`, GGST `false`). `ggst.available = true`.
  - `progress::start_for(raw: Option<&str>, notation: NotationMode) -> Progress` — nada salvo: padrão com a notação dada; senão `load_progress(raw)`.

- [ ] **Step 1: Write the failing tests**
  - `notation.rs`: `notacao_do_strive` — `tokenize_with("c.S > 2H > 236S RC 66", &GGST)` dá `[Text "c.", Button "S", Sep ">", Dir "2", Button "H", Sep ">", Dir "236", Button "S", Text "RC", Dir "66"]`; `to_arrows_with("j.D", &GGST) == "j.D"`; `tokenize_with("632146H", &GGST)` termina em `Button "H"`; `notacao_do_sf6_nao_muda` — `tokenize("2MK xx 236HP")` igual a `tokenize_with(…, &SF6)`.
  - `data.rs`: `cada_jogo_tem_seu_conteudo` — `content_for("ggst").get_character("sol")` existe; `content_for("ggst").get_character("ryu")` é `None`; `content_for("sf6").characters().len() == 30`; `combos_do_strive_usam_recursos_do_strive` — todo combo do `ggst` tem `resource ∈ GGST.resources`; `comandos_do_strive_sao_legiveis` — em todo input do `ggst` (combos, specials, supers, key_moves), nenhum token `Text` de uma só letra maiúscula; `guia_do_strive` — 3 guias, `control_types()` vazio, glossário com `RC`.
  - `games.rs`: troca `sf6_e_o_unico_disponivel` por `sf6_e_strive_disponiveis` (disponíveis `["sf6", "ggst"]`); `load_game(Some("ggst"))` é `Some`; `tekken8` continua `None`; `textos_por_jogo` — `GAMES[2].supers_title == "Overdrives"`, `GAMES[2].progress_key == "hitconfirm:progress:ggst"`, `GAMES[0].progress_key == "sf6guia:progress"`.
  - `progress.rs`: `progresso_novo_herda_a_notacao` — `start_for(None, Numpad).notation == Numpad` e `learned` vazio; `start_for(Some(r#"{"learned":["a"],"notation":"arrows"}"#), Numpad).notation == Arrows`.
- [ ] **Step 2:** `cargo test -p sf6-core` — Expected: FAIL (itens não existem).
- [ ] **Step 3: Implement.** `content_for` usa um `OnceLock<Content>` por jogo. O Sol do `ggst/characters.json` segue o formato do SF6 (Task 3 descreve como o conteúdo é feito).
- [ ] **Step 4:** `cargo test --workspace` — Expected: PASS. A UI ainda compila (usa as funções livres do SF6).
- [ ] **Step 5: Commit** — `feat(core): conteúdo, notação e textos por jogo`

### Task 2: Interface — tudo segue o jogo escolhido

**Files:**
- Move: `ui/art/portraits` → `ui/art/sf6/portraits`; `ui/art/icons` → `ui/art/sf6/icons`; criar `ui/art/ggst/{portraits,icons}/sol.webp`
- Modify: `ui/src/state.rs`, `ui/src/app.rs`, `ui/src/components/{art,input_string,combo_row,sidebar}.rs`, `ui/src/pages/{home,characters,character_detail,combos,controls,games,training}.rs`, `ui/styles.css`, `core/tests/art.rs`
- Create: `ui/src/pages/training_preview.rs`, `tests/e2e/ggst.spec.ts`, `tests/e2e/fixtures-ggst.ts`
- Modify tests: `tests/e2e/jogos.spec.ts` (Strive agora abre)

**Interfaces:**
- Consumes: tudo de Task 1.
- Produces: `AppState::content(&self) -> &'static Content`, `AppState::notation(&self) -> &'static Notation`, `AppState::current_game(&self) -> &'static Game` (sem escolha → SF6); `Portrait`/`Face` com `#[prop(optional)] game: Option<&'static str>` (padrão: jogo atual) servindo `art/{game}/portraits/{id}.webp`.
- Behavior:
  - Progresso: carregado de `current_game().progress_key`; `choose_game` troca o progresso (com `start_for`, herdando a notação em uso) **antes** de trocar `game`; o `Effect` de salvar grava na chave do jogo atual.
  - Escolha de jogo: o cartão do Strive é botão com `<Portrait game=Some("ggst") id="sol">`; texto "N lutadores, combos e treino" do próprio jogo (Strive: "N lutadores e combos", porque o Treino não lê comandos ainda).
  - Textos: rodapé do menu `"Conteúdo de referência: {reference}. Confira no Training Mode."`; detalhe com `h2` `{supers_title}` e legenda `"Especiais de {nome}{specials_suffix}"`; lista de personagens `"…golpes especiais, {supers_title}, plano de jogo e combos."`; seção "Clássico ou Moderno?" só quando `control_types()` não está vazio; filtro de recurso com `current_game().resources`.
  - Botões: `InputString` usa `s.notation()`; classes `cap--slash` (S), `cap--heavy` (H), `cap--dust` (D) com cores próprias (S verde, H vermelho, D laranja; texto escuro onde precisar para AA).
  - Treino: com `reads_inputs == false` mostra `TrainingPreview`: seletor de lutador e combo, comando em `InputString` grande e a frase "A leitura dos comandos do Guilty Gear -Strive- chega na próxima versão. Por enquanto, use o Training Mode do jogo."; sem calibração nem atalhos.
  - `lastCharacter`/`lastCombo` de outro jogo: `get_character` no conteúdo atual dá `None` e o Início some com o "Continuar"; o Treino cai no primeiro combo.

- [ ] **Step 1: Write the failing tests** (`ggst.spec.ts`; fixture que grava `hitconfirm:jogo=ggst` se ausente)
  - `'escolher o Strive leva ao quiz e ao início do Strive'` (sem fixture): escolher Strive → quiz → Pular → `.brand__tag` "para Guilty Gear -Strive-"; rodapé contém "Guilty Gear -Strive-".
  - `'o elenco e a página do lutador são do Strive'`: Personagens tem `Sol Badguy` e não tem `Ryu`; página do Sol tem `h2` "Overdrives", não tem "Super Arts", tem `img.detail__portrait` com `src` contendo `art/ggst/portraits/sol.webp`.
  - `'comandos do Strive mostram os botões do Strive'`: no Sol, existe `.cap--slash` com texto "S".
  - `'filtros de combo usam Tensão'`: opção "Tensão" existe; "Barra Drive" não.
  - `'progresso separado por jogo'`: marca um combo do Sol como aprendido → Trocar jogo → SF6 → Início mostra `0 de` → Trocar jogo → Strive → `1 de`; `localStorage['sf6guia:progress']` não contém o id do combo do Sol.
  - `'quem usa números no SF6 abre o Strive em números'`: SF6 com `"notation":"numpad"` → Trocar jogo → Strive → Pular → botão "Números" com `aria-pressed=true`.
  - `'último lutador de outro jogo não quebra o início'`: progresso do Strive com `"lastCharacter":"ryu","lastCombo":"ryu-x"` → Início sem "Continuar com"; Treino abre.
  - `'treino do Strive só mostra o combo'`: Treino mostra "chega na próxima versão", um `.input` com botões, e nenhum botão "Calibrar"/"Estou do lado direito".
  - `'controles do Strive sem Clássico ou Moderno'`: Controles não tem heading "Clássico ou Moderno?" e tem "Hitbox".
  - `jogos.spec.ts`: `'em breve não é clicável'` passa a esperar 2 botões (SF6, Strive), "Em breve" 1 vez, e só Tekken sem botão.
  - `core/tests/art.rs`: confere `sf6` e `ggst` (cada lutador de cada jogo tem retrato e rosto em `ui/art/<jogo>/…`, sem sobras).
- [ ] **Step 2:** Run `npx playwright test tests/e2e/ggst.spec.ts tests/e2e/jogos.spec.ts --trace off --reporter=line` e `cargo test -p sf6-core --test art` — Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4:** Run todas as verificações — Expected: PASS (SF6 inteiro verde).
- [ ] **Step 5: Commit** — `feat(ui): o app segue o jogo escolhido; Strive abre`

### Task 3: Conteúdo do Strive — lutadores A–I (com arte)

**Files:**
- Modify: `core/data/ggst/characters.json`; Create: `ui/art/ggst/{portraits,icons}/<id>.webp`
- Test: `core/tests/data.rs`

**How the content is made (vale para as Tasks 3–5):**
- Script de apoio no scratchpad baixa pela API (`api.php?action=parse&page=GGST/<Nome>&prop=wikitext` e `GGST/<Nome>/Combos`) e gera um resumo por lutador: abertura do Overview, `pickMe`/`avoidMe`, seções "Special Moves"/"Overdrives" com o `InputBadge`, e as linhas `GGST-ComboTableRow` (combo sem templates, posição, dano, dificuldade, notas, `checkedVersion`).
- Por lutador: `id` = slug do primeiro nome usado pela comunidade (`sol`, `ky`, `may`, `axl`, `chipp`, `potemkin`, `faust`, `millia`, `zato`, `ramlethal`, `leo`, `nagoriyuki`, `giovanna`, `anji`, `ino`, `goldlewis`, `jacko`, `happy-chaos`, `baiken`, `testament`, `bridget`, `sin`, `bedman`, `asuka`, `johnny`, `elphelt`, `aba`, `slayer`, `dizzy`, `venom`, `unika`, `lucy`, `jam`, `robo-ky`, `ragna`); `name` como no jogo; resumo, 3 fortes, 2–3 fracos, especiais e Overdrives com inputs da Dustloop, 2–3 golpes-chave, 3–4 passos de plano de jogo; 2–4 combos (≥1 fácil sem recurso; dificuldade 1 = Very Easy/Easy, 2 = Medium, 3 = Hard/Very Hard; `resource` `tension` se tem RC/YRC/PRC/RRC ou Overdrive; sem WA/BRC); `damage` = primeiro número da Dustloop; `tip` reescrita; `patch` = `checkedVersion`.
- Arte: `GGST_<Nome>_Portrait.png` e `GGST_<Nome>_Icon.png` (`api.php?action=query&titles=File:…&prop=imageinfo&iiprop=url`), convertidos como no SF6.

- [ ] **Step 1:** Teste `elenco_do_strive_parcial` em `data.rs`: os ids `aba anji asuka axl baiken bedman bridget chipp elphelt faust giovanna goldlewis happy-chaos ino` + `sol` estão em `content_for("ggst")`. Run — FAIL.
- [ ] **Step 2:** Gerar os resumos, escrever os 14 lutadores, baixar a arte.
- [ ] **Step 3:** `cargo test --workspace` — PASS (inclui legibilidade dos comandos e a arte).
- [ ] **Step 4: Commit** — `feat(dados): lutadores do Strive de A.B.A a I-No`

### Task 4: Conteúdo do Strive — lutadores J–R

- [ ] Mesmo processo da Task 3 para `jacko jam johnny ky leo lucy may millia nagoriyuki potemkin dizzy ragna ramlethal robo-ky` (teste `elenco_do_strive_parcial` ganha esses ids). Commit — `feat(dados): lutadores do Strive de Jack-O' a Robo-Ky`

### Task 5: Conteúdo do Strive — lutadores S–Z, elenco completo

- [ ] Mesmo processo para `sin slayer testament unika venom zato` (o Sol já existe). O teste vira `elenco_completo_do_strive`: exatamente os 35 ids listados na Task 3, e ao menos 70 combos no Strive. Commit — `feat(dados): elenco completo do Strive`

### Task 6: Fechamento — rolagem, README e conferência visual

**Files:** Modify `tests/e2e/rolagem.spec.ts`, `README.md`

- [ ] **Step 1:** `rolagem.spec.ts` ganha: as cinco telas do menu também no Strive; sobra ≤48 px na página de um lutador (SF6 e Strive); escolha de jogo e quiz sem rolar a janela. Run — Expected: PASS ou FAIL; se falhar, corrigir o CSS que sobra.
- [ ] **Step 2:** README: seção do Strive (o que tem, que o Treino lê comandos só no SF6 por enquanto) e crédito "Os retratos e rostos dos lutadores do Guilty Gear -Strive- (em `ui/art/ggst`) são arte oficial, © ARC SYSTEM WORKS, obtida na wiki Dustloop e usada sem fins comerciais; se a dona pedir, elas saem do projeto." Ajustar o caminho `ui/art/sf6` no crédito da Capcom.
- [ ] **Step 3:** Capturas (escolha de jogo, elenco do Strive, página de um lutador, combos) e todas as verificações — Expected: PASS.
- [ ] **Step 4: Commit** — `docs: Strive no README; rolagem conferida nos dois jogos`
