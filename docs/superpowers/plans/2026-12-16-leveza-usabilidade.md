# Leveza e usabilidade Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Deixar o app leve enquanto fica aberto ao lado do jogo e mais rápido de usar.

**Architecture:** Ajustes no hook de entradas (`useInputs`), no Treino, no processo principal do Electron (throttling por tela),
no CSS (fundo e sombras) e na navegação (atalhos). Progresso ganha `lastCombo`.

**Tech Stack:** Electron 45, React 19, TypeScript, Vitest, Playwright. Sem dependências novas.

**Spec:** `docs/superpowers/specs/2026-12-16-leveza-usabilidade-design.md`

## Global Constraints
- Sem dependências novas. Nomes acessíveis atuais preservados. Testes existentes verdes.
- Treino continua lendo teclado/controle com o jogo em foco (Electron).

## Review Focus
- Controle ligado depois de abrir o Treino precisa ser notado (evento ou sonda) sem recarregar.
- Atalhos não podem disparar enquanto se digita na busca/seleção, nem com Ctrl/Alt, nem no Treino.
- Espaço como tecla de jogo continua funcionando com foco de clique num botão do Treino.
- Sair do Treino (inclusive recarregar) devolve o throttling normal.
- Dois controles ao mesmo tempo: soltar um não pode "soltar" o mesmo botão segurado no outro.

---

### Task 1: Entradas leves e vários controles

**Files:** Modify `src/lib/input/bindings.ts`, `src/lib/input/useInputs.ts`, `src/pages/Training.tsx`. Test `tests/input-bindings.test.ts` (ou o arquivo de testes de bindings existente), `tests/e2e/leveza.spec.ts` (novo).

**Interfaces:** Produces `mergePads(snaps: ReadonlyArray<PadSnapshot>): PadSnapshot | null` (botões: OR por índice; eixos: valor de maior módulo por índice; lista vazia → null).

- [ ] **Step 1: Testes que falham**
  - unit `mergePads`: `[]` → `null`; dois controles, botão 2 só no segundo → `buttons[2].pressed` true; eixo 0 `-0.2` e `0.9` → `0.9`; tamanhos diferentes somam até o maior.
  - e2e `sem controle não há consulta rápida`: `addInitScript` registra os atrasos de `setInterval` ativos; no Treino sem controle, nenhum intervalo < 100 ms ativo.
  - e2e `controle conectado volta a consulta rápida`: script falsifica `navigator.getGamepads` com um controle e dispara `gamepadconnected`; passa a existir intervalo ≤ 10 ms.
  - e2e `relógio só corre durante a tentativa`: no Treino parado, nenhum intervalo de 150 ms ativo; depois de apertar ↓+MK (tentativa em andamento) existe; depois de terminar, some.
  - e2e `segundo controle também conta`: dois controles falsos, LP no segundo → histórico mostra LP.
- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar** `mergePads`; `useInputs` lê todos os controles via `mergePads`, consulta a 4 ms só com controle conectado, senão sonda a 1 s + `gamepadconnected`/`gamepaddisconnected`; nome mostrado = nomes juntos; Treino liga o intervalo do relógio só com `started && !done`.
- [ ] **Step 4: Rodar e ver passar** (vitest + e2e inteira).
- [ ] **Step 5: Commit** — `perf(treino): sem consulta rápida sem controle, relógio só na tentativa, vários controles`.

### Task 2: Electron só fica acordado no Treino; instalador menor; visual mais barato

**Files:** Modify `electron/main.cjs`, `electron/preload.cjs`, `src/env.d.ts`, `src/pages/Training.tsx`, `src/styles.css`, `package.json`. Test `tests/e2e/electron.spec.ts`, `tests/e2e/leveza.spec.ts`, `tests/package.test.ts` (novo).

- [ ] **Step 1: Testes que falham**
  - electron: ao abrir, `webContents.getBackgroundThrottling()` = true; no Treino = false; voltar ao Início = true; recarregar no Treino = true.
  - e2e: `body` com `background-attachment` diferente de `fixed`; `.tile` e `.combo` com `filter` `none`; `.hero__step` com `animation-iteration-count` `3`.
  - unit `package.test.ts`: `build.compression` = `maximum`; `build.electronLanguages` = `['pt-BR', 'en-US']`.
- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar** `backgroundThrottling: true` na criação; IPC `window:background` (só da nossa janela) → `setBackgroundThrottling(!on)`; reset em `did-start-loading`; ponte `setBackgroundActive`; Treino liga ao montar e desliga ao desmontar. CSS: fundo numa camada `body::before` fixa; sem `filter` em `.tile`/`.combo`; laço 3×. `backgroundColor` da janela = `#16132a`. package.json: compressão e idiomas.
- [ ] **Step 4: Rodar e ver passar** (vitest + e2e + electron).
- [ ] **Step 5: Commit** — `perf: app desacelera fora do treino, fundo e sombras mais baratos, instalador menor`.

### Task 3: Atalhos, último combo e Espaço nos botões do Treino

**Files:** Modify `src/App.tsx`, `src/components/Sidebar.tsx`, `src/lib/progress.ts`, `src/pages/Training.tsx`, `src/lib/input/useInputs.ts`, `src/styles.css`. Test `tests/progress.test.ts`, `tests/e2e/usabilidade.spec.ts` (novo).

**Interfaces:** `Progress.lastCombo?: string`; `withLastCombo(p, id): Progress`; Training recebe `onComboChange(id)` via contexto (`setLastCombo`).

- [ ] **Step 1: Testes que falham**
  - unit: `loadProgress` mantém `lastCombo` válido e descarta só ele se inválido; `withLastCombo`.
  - e2e: no Início, tecla `3` abre Personagens; `5` abre Treino; no Treino, `1` não sai; digitando `2` na busca de Personagens não troca; `Control+2` não troca; o menu mostra os números.
  - e2e: escolher Ken/um combo no Treino, ir ao Início e voltar ao Treino pelo menu → o mesmo combo; recarregar → o mesmo.
  - e2e: no Treino, Tab até `Pausar leitura` + Espaço → `aria-pressed` true; clicar em `Estou do lado direito` com o mouse e apertar Espaço → o botão não muda de novo e o histórico mostra ↑.
- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar** atalhos no App (keydown sem modificadores, fora de input/select/textarea, página ≠ treino) com `aria-keyshortcuts` e número visível no menu; `lastCombo` no progresso, Treino usa quando `initialCombo` não vem e salva ao trocar; `useInputs`: se a tecla é Espaço/Enter e o foco é um botão com `:focus-visible`, deixa o navegador apertar o botão e não conta como tecla de jogo.
- [ ] **Step 4: Rodar e ver passar** (vitest + e2e + electron).
- [ ] **Step 5: Commit** — `feat(usabilidade): atalhos 1–5, treino lembra o último combo, Espaço aperta botão focado pelo teclado`.
