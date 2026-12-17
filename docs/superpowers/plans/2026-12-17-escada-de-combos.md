# Escada de combos e "quando usar" — plano de implementação

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Todo lutador do SF6 e do Strive ganha uma escada de combos Fácil → Média → Difícil tirada das wikis, e todo combo ganha uma situação e uma frase "Quando usar", com filtro por situação.

**Architecture:** O core ganha o enum `Situation` e dois campos opcionais no `Combo` (opcionais só para o JSON carregar durante a transição; os testes de dados exigem que estejam preenchidos). A UI mostra a etiqueta e a frase no card, filtra por situação e ordena os combos do lutador por dificuldade. Os dados vêm de scripts no scratchpad (SuperCombo para o SF6, Dustloop para o Strive) e são curados à mão, lutador a lutador, em lotes.

**Tech Stack:** Rust (core `sf6-core`, UI Leptos 0.8 CSR por Trunk, casca Tauri 2), Playwright, Python só nos scripts de extração do scratchpad.

**Spec:** `docs/superpowers/specs/2026-12-17-escada-de-combos-design.md`

## Global Constraints

- Escada: todo lutador com ≥ 2 combos de dificuldade 1, ≥ 2 de 2 e ≥ 2 de 3; no máximo 9 combos.
- Dificuldade: wiki Very Easy / Easy → 1; Medium → 2; Hard / Very Hard → 3.
- Situação: exatamente uma por combo, valores `confirmacao` "Confirmação", `punicao` "Punição", `anti_aereo` "Anti-aéreo", `counter` "Counter Hit", `canto` "Canto", `pulo` "Pulando". Canto vence quando a wiki restringe ao canto; Punish Counter, Drive Impact e Perfect Parry são Punição; arremessos e meaties não entram.
- "Quando usar": uma frase em português, ≤ 120 caracteres. `tip` fica só com execução.
- Nada inventado: todo combo novo vem da SuperCombo (SF6) ou da Dustloop (Strive). Sem Burst (WA/BRC) no Strive. Combos de várias barras Drive, SA2/SA3 ou Tensão inteira podem entrar.
- Combos atuais: nenhum removido, id (`lutador-slug(nome)`) preservado; comando e dano podem ser corrigidos para a rota atual da wiki quando for o mesmo combo.
- Nenhuma notação sem explicação no glossário do jogo.
- Scripts e caches só no scratchpad, User-Agent "hit-confirm-art/1.0", Python com `-I`.
- Commits terminam com as linhas Co-Authored-By/Claude-Session da sessão; sem nomes de modelo.
- Antes de cada commit: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo clippy -p sf6-ui --target wasm32-unknown-unknown -- -D warnings`, `cargo clippy -p sf6-guia --target x86_64-pc-windows-msvc -- -D warnings`, `cargo test --workspace`; nas tasks com UI também `npx playwright test --trace off --reporter=line`.

## Review Focus

1. Progresso salvo continua valendo: todo id de combo que existe hoje (59 do SF6 + 139 do Strive) continua existindo depois — teste `ids_atuais_continuam` na Task 1, contra a lista congelada.
2. O Treino do SF6 julga os combos novos: todo combo do SF6 tem ao menos um passo verificável em `parse_combo` (senão a tela de Treino não teria nada a conferir) — teste nas Tasks 2–4.
3. Filtro sem resultado (lutador + situação que ele não tem) mostra "Nenhum combo encontrado", não uma lista vazia muda — e2e na Task 1.
4. Frases longas não estouram o card nem fazem a página rolar além do conteúdo: limite de 120 caracteres testado nos dados e `rolagem.spec.ts` continua verde — Tasks 2–7 e 8.
5. Notação nova nos dois jogos é toda explicada pelo glossário do jogo — teste do SF6 criado na Task 2; o do Strive já existe e continua valendo nas Tasks 5–7.

---

### Task 1: Situação no core e na tela

**Files:**
- Modify: `core/src/data.rs`, `core/src/filters.rs`
- Modify: `ui/src/components/combo_row.rs`, `ui/src/pages/combos.rs`, `ui/src/pages/character_detail.rs`, `ui/styles.css`
- Modify: `core/data/sf6/characters.json` (só os combos atuais do Ryu ganham `situation` e `when`)
- Create: `core/tests/fixtures/combo-ids-2026-12-17.txt` (os 198 ids atuais, um por linha, gerados do JSON antes de qualquer mudança)
- Test: `core/tests/filters.rs`, `core/tests/data.rs`, `tests/e2e/situacao.spec.ts`

**Interfaces:**
- Produces:
  - `pub enum Situation { Confirmacao, Punicao, AntiAereo, Counter, Canto, Pulo }` em `data.rs`, serde `snake_case` (`"anti_aereo"`), com `pub const ALL: [Situation; 6]`, `pub fn id(self) -> &'static str`, `pub fn from_id(s: &str) -> Option<Situation>` (como `Resource`).
  - `pub fn situation_label(s: Situation) -> &'static str` em `data.rs` com os rótulos das Global Constraints.
  - `Combo` ganha `pub situation: Option<Situation>` e `pub when: Option<String>` (`#[serde(default)]`).
  - `ComboFilter` ganha `pub situation: Option<Situation>`.
  - `pub fn by_difficulty(combos: &[Combo]) -> Vec<&Combo>` em `filters.rs`: ordem estável por `difficulty`.

- [ ] **Step 1: Congele os ids atuais** — gere `core/tests/fixtures/combo-ids-2026-12-17.txt` com todos os `combo.id` de `core/data/sf6/characters.json` e `core/data/ggst/characters.json`, em ordem de arquivo (198 linhas).

- [ ] **Step 2: Escreva os testes que falham**

```rust
// core/tests/data.rs
#[test]
fn ids_atuais_continuam() {
    let ids: HashSet<String> = ["sf6", "ggst"].iter()
        .flat_map(|g| content_for(g).all_combos().iter().map(|c| c.combo.id.clone()).collect::<Vec<_>>())
        .collect();
    for id in include_str!("fixtures/combo-ids-2026-12-17.txt").lines() {
        assert!(ids.contains(id), "combo sumiu: {id}");
    }
}

#[test]
fn situacoes_tem_id_e_rotulo() {
    assert_eq!(Situation::ALL.len(), 6);
    assert_eq!(Situation::from_id("anti_aereo"), Some(Situation::AntiAereo));
    assert_eq!(situation_label(Situation::Counter), "Counter Hit");
    assert_eq!(situation_label(Situation::Pulo), "Pulando");
    let ryu = content_for("sf6").get_character("ryu").unwrap();
    assert!(ryu.combos.iter().all(|c| c.situation.is_some() && c.when.as_deref().is_some_and(|w| !w.is_empty())));
}

// core/tests/filters.rs
#[test]
fn filtra_por_situacao() {
    // monte 3 ComboWithCharacter à mão com situações Punicao, Canto e None
    // ComboFilter { situation: Some(Situation::Canto), ..Default::default() } devolve só o de Canto
}

#[test]
fn combos_do_lutador_em_ordem_de_dificuldade() {
    // combos com dificuldades [2, 1, 3, 1] → by_difficulty devolve [1, 1, 2, 3], e os dois de dificuldade 1 na ordem original
}
```

(`get_character` em `Content`: use o acessor que já existe; se não existir, procure por id em `characters()`.)

- [ ] **Step 3: Rode e veja falhar** — `cargo test -p sf6-core --test data --test filters`. Esperado: erro de compilação, porque `Situation` e `by_difficulty` não existem.

- [ ] **Step 4: Implemente** `Situation`, `situation_label`, os campos novos, o filtro e `by_difficulty`. Preencha `situation` e `when` nos combos atuais do Ryu seguindo as regras do spec.

- [ ] **Step 5: Rode e veja passar** — `cargo test --workspace`. Esperado: tudo verde.

- [ ] **Step 6: Escreva o e2e que falha** em `tests/e2e/situacao.spec.ts` (use `test` de `./fixtures`):
  - `filtro por situação`: em Combos, o select de rótulo "Situação" tem "Qualquer" e as 6 opções. Ao escolher "Anti-aéreo", todo `.combo` visível tem a etiqueta `.combo__situation` com o texto "Anti-aéreo". "Limpar filtros" (o botão de limpar que já existe) volta o select para "Qualquer".
  - `card mostra quando usar`: na página do Ryu, todo `.combo` tem `.combo__when` começando com "Quando usar:".
  - `filtro sem resultado avisa`: personagem "Lily" + qualquer situação → "Nenhum combo encontrado".
  - `lutador em ordem de dificuldade`: na página do Ryu, a sequência das classes `diff--N` dos combos não diminui.

- [ ] **Step 7: Rode e veja falhar** — `npx playwright test tests/e2e/situacao.spec.ts --trace off --reporter=line`. Esperado: FAIL, porque não há select "Situação" nem `.combo__situation`.

- [ ] **Step 8: Implemente na UI**
  - `ComboRow`: etiqueta `<span class="combo__situation">` dentro de `.combo__meta`, logo depois da dificuldade (só quando `situation` for `Some`). Abaixo da meta, `<p class="combo__when"><strong>"Quando usar: "</strong>{when}</p>` antes de `.combo__tip`.
  - `Combos`: select "Situação" depois de "Recurso", com o mesmo padrão `option(...)`, ligado a `ComboFilter.situation` e incluído no limpar.
  - `CharacterDetail`: lista `by_difficulty(&c.combos)`.
  - CSS: etiqueta no mesmo estilo discreto da meta (sem cor nova chamativa).

- [ ] **Step 9: Rode e veja passar** — a suíte inteira de checks das Global Constraints. Esperado: tudo verde, incluindo `rolagem.spec.ts`.

- [ ] **Step 10: Commit** — `feat: situação e "quando usar" nos combos, com filtro`.

---

### Task 2: SF6 — escada de Ryu a Marisa

**Files:**
- Modify: `core/data/sf6/characters.json` (ryu ken chun-li guile luke jamie kimberly juri manon marisa)
- Modify (se a notação pedir): `core/data/sf6/devices.json` (glossário)
- Test: `core/tests/data.rs`
- Scratch (não commitar): `T/tools/supercombo.py` (T = scratchpad da sessão), cache em `T/supercombo/`

**Interfaces:**
- Consumes: `Situation`, `Combo.situation`, `Combo.when` (Task 1); `sf6_core::input::combo::parse_combo(&str) -> Vec<Step>` (`Step.verifiable`).
- Produces (em `core/tests/data.rs`, reusados nas Tasks 3–7):
  - `fn assert_escada(ch: &Character)`: ≥2 de cada dificuldade 1/2/3, ≤9 combos, todo combo com `situation` e `when` preenchidos, `when` com até 120 caracteres.
  - `fn assert_glossario(game: usize)`: generaliza `glossario_do_strive_explica_a_notacao_usada` para receber o índice em `GAMES`; o teste do Strive passa a chamar `assert_glossario(2)`.

- [ ] **Step 1: Escreva os testes que falham**

```rust
const SF6_LOTE_1: &str = "ryu ken chun-li guile luke jamie kimberly juri manon marisa";

#[test]
fn escada_do_sf6_lote_1() {
    for id in SF6_LOTE_1.split_whitespace() {
        assert_escada(content_for("sf6").get_character(id).unwrap());
    }
}

#[test]
fn treino_do_sf6_julga_todo_combo() {
    for c in content_for("sf6").all_combos() {
        assert!(parse_combo(&c.combo.input).iter().any(|s| s.verifiable), "{}: nada verificável", c.combo.id);
    }
}

#[test]
fn glossario_do_sf6_explica_a_notacao_usada() { assert_glossario(0); }
```

- [ ] **Step 2: Rode e veja falhar** — `cargo test -p sf6-core --test data escada_do_sf6_lote_1`. Esperado: FAIL (Ryu sem combos de dificuldade 3).

- [ ] **Step 3: Extraia da SuperCombo** — o script lê, pela API `api.php?action=parse&page=Street_Fighter_6/<Nome>/Combos&prop=wikitext`, cada `SF6-ComboTableItem` (`Combo`, `Position`, `Damage`, `Drive`, `Super`, `Difficulty`, `Notes`) junto com o título da tabela/aba em que está (Light Starter, Punish Counter, Anti-air, Corner…). Ele limpa `{{clr|N|x}}` → `x` e sugere a dificuldade (regra das Global Constraints), o recurso e a situação (pela aba/tabela e pela posição).

- [ ] **Step 4: Cure os 10 lutadores**
  - Complete a escada escolhendo da wiki: rotas mais comuns, sem notas de patch antigo.
  - Regradue os combos atuais pela wiki.
  - Escreva `situation`, `when` (aplicação) e `tip` (execução) de cada combo.
  - Converta a notação da SuperCombo para a do app quando diferir. Nenhum token que o glossário não explique: se aparecer, ou troque pelo equivalente, ou acrescente ao glossário do SF6.
  - Se a wiki não tiver 2 difíceis para algum lutador: complete com o nível mais alto disponível, registre a decisão e trate no teste com uma exceção nomeada e comentada.

- [ ] **Step 5: Rode e veja passar** — `cargo test --workspace`. Esperado: verde.

- [ ] **Step 6: Commit** — `feat(dados): escada de combos do SF6, de Ryu a Marisa`.

---

### Task 3: SF6 — escada de JP a Akuma

**Files:** `core/data/sf6/characters.json` (jp zangief dee-jay cammy lily e-honda blanka dhalsim rashid aki ed akuma), `core/tests/data.rs`
**Interfaces:** Consumes `assert_escada`, `assert_glossario` (Task 2).

- [ ] **Step 1:** Teste `escada_do_sf6_lote_2` com a constante `SF6_LOTE_2` (os 12 ids acima), no padrão da Task 2.
- [ ] **Step 2:** Rode e veja falhar. Esperado: FAIL (a Lily não tem combos).
- [ ] **Step 3:** Cure os 12 lutadores como no Step 4 da Task 2.
- [ ] **Step 4:** `cargo test --workspace`. Esperado: verde.
- [ ] **Step 5:** Commit — `feat(dados): escada de combos do SF6, de JP a Akuma`.

---

### Task 4: SF6 — escada de M. Bison a Ingrid

**Files:** `core/data/sf6/characters.json` (m-bison terry mai elena sagat c-viper alex ingrid), `core/tests/data.rs`, `tests/e2e/situacao.spec.ts`

- [ ] **Step 1:** Teste `escada_completa_do_sf6`: `assert_escada` em todos os 30 lutadores do SF6. Substitui os testes dos lotes 1 e 2. Junto, `situacao_em_todo_combo_do_sf6`: nenhum combo do SF6 com `situation` ou `when` vazio.
- [ ] **Step 2:** Rode e veja falhar. Esperado: FAIL nos 8 lutadores restantes.
- [ ] **Step 3:** Cure os 8 lutadores como no Step 4 da Task 2. Se a SuperCombo não tiver página de combos de algum lutador mais novo: registre a decisão, use os combos que existirem e marque esses combos com `review: true` ("Revisar no Training Mode").
- [ ] **Step 4:** Troque o e2e `filtro sem resultado avisa` para um par lutador + situação que de fato não exista nos dados novos (a Lily passa a ter combos).
- [ ] **Step 5:** Suíte inteira das Global Constraints. Esperado: verde.
- [ ] **Step 6:** Commit — `feat(dados): escada de combos completa no SF6`.

---

### Task 5: Strive — escada de Sol a Leo

**Files:** `core/data/ggst/characters.json` (sol ky may axl chipp potemkin faust millia zato ramlethal leo), `core/tests/data.rs`; scratch `T/tools/digest.py` e `T/tools/build.py`
**Interfaces:** Consumes `assert_escada`, `assert_glossario` (Task 2).

- [ ] **Step 1:** Teste `escada_do_strive_lote_1` com `GGST_LOTE_1` (os 11 ids acima).
- [ ] **Step 2:** Rode e veja falhar. Esperado: FAIL (nenhum combo de dificuldade 3).
- [ ] **Step 3:** Corrija o mapeamento de dificuldade do `digest.py` (Very Easy/Easy → 1, Medium → 2, Hard/Very Hard → 3) e faça ele sugerir a situação: tabela/seção de Counter Hit → `counter`, posição de canto → `canto`, arranque `j.` → `pulo`, anti-air → `anti_aereo`, punish → `punicao`, resto → `confirmacao`.
- [ ] **Step 4:** Cure os 11 lutadores como no Step 4 da Task 2, com a fonte Dustloop e o glossário do Strive. Sem WA/BRC.
- [ ] **Step 5:** `cargo test --workspace`. Esperado: verde.
- [ ] **Step 6:** Commit — `feat(dados): escada de combos do Strive, de Sol a Leo`.

---

### Task 6: Strive — escada de Nagoriyuki a Asuka

**Files:** `core/data/ggst/characters.json` (nagoriyuki giovanna anji ino goldlewis jacko happy-chaos baiken testament bridget sin bedman asuka), `core/tests/data.rs`

- [ ] **Step 1:** Teste `escada_do_strive_lote_2` com `GGST_LOTE_2` (os 13 ids acima).
- [ ] **Step 2:** Rode e veja falhar.
- [ ] **Step 3:** Cure os 13 lutadores como na Task 5.
- [ ] **Step 4:** `cargo test --workspace`. Esperado: verde.
- [ ] **Step 5:** Commit — `feat(dados): escada de combos do Strive, de Nagoriyuki a Asuka`.

---

### Task 7: Strive — escada de Johnny a Ragna

**Files:** `core/data/ggst/characters.json` (johnny elphelt aba slayer dizzy venom unika lucy jam robo-ky ragna), `core/tests/data.rs`

- [ ] **Step 1:** Teste `escada_completa_do_strive` (os 35 lutadores) e `situacao_em_todo_combo_do_strive`. Substituem os testes dos lotes.
- [ ] **Step 2:** Rode e veja falhar.
- [ ] **Step 3:** Cure os 11 lutadores como na Task 5.
- [ ] **Step 4:** `cargo test --workspace`. Esperado: verde.
- [ ] **Step 5:** Commit — `feat(dados): escada de combos completa no Strive`.

---

### Task 8: Fechamento — README, telas e conferência

**Files:** `README.md`, `tests/e2e/ggst.spec.ts`

- [ ] **Step 1:** E2E no Strive (`ggst.spec.ts`): o select "Situação" existe em Combos, e a página do Sol mostra combos "Difícil" depois dos "Fácil".
- [ ] **Step 2:** Rode e veja passar. Os dados das Tasks 5–7 já cobrem esse caso, então este teste é de guarda; se passar de primeira, registre isso no ledger.
- [ ] **Step 3:** README: na seção de combos de cada jogo, explique a escada (Fácil → Difícil, ≥2 de cada) e a etiqueta "Quando usar", e atualize os totais de combos.
- [ ] **Step 4:** Suíte inteira das Global Constraints. Esperado: verde.
- [ ] **Step 5:** Capturas a 2× (Combos com o filtro Situação no SF6, página do Ryu, página do Sol). Confira visualmente se o card com etiqueta + "Quando usar" não aperta nem quebra.
- [ ] **Step 6:** Commit — `docs: escada de combos no README`.
