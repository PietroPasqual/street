# Botões vivos Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Trocar os botões de ação e as teclas dos comandos por um sistema próprio, chapado e com base que afunda, mais vivo e sem cara de web 2.0.

**Architecture:** CSS em `src/styles.css` (família `.btn` com `--primary`/`--secondary`, novas regras de `.cap`), troca de
`className` nos componentes que usam `.learn`, `.toggle` e `.continue`, e uma classe `log__row--new` na linha mais nova do histórico do Treino.

**Tech Stack:** React 19, TypeScript, CSS puro, Vitest, Playwright. Sem dependências novas.

**Spec:** `docs/superpowers/specs/2026-12-16-botoes-vivos-design.md`

## Global Constraints
- Texto dos botões com contraste AA (≥ 4.5:1) sobre o próprio fundo.
- Nada de degradê nem reflexo em botões e teclas (`background-image: none`).
- Base sólida sem desfoque: botões 4 px, teclas 3 px; hover sobe 1 px, `:active` afunda; transições ≤ 120 ms; animação do aperto ≤ 150 ms.
- `prefers-reduced-motion: reduce` desliga deslocamento e animação; `forced-colors` mantém bordas; foco visível.
- Nomes acessíveis e `aria-pressed` inalterados (os e2e dependem deles).

## Review Focus
- Janela compacta do Treino (620×340): os botões novos (mais altos por causa da base) não podem empurrar o placar para fora.
- Foco pelo teclado: o anel amarelo não pode sumir atrás da base nem do botão primário amarelo.
- Alto contraste: botões e teclas com borda visível; força leve/média/pesada ainda distinguível.
- Força do golpe sem depender de cor: leve, médio e pesado com fundos diferentes.
- Movimento reduzido: nada se desloca no hover, no clique nem no histórico.

---

### Task 1: Botões de ação

**Files:**
- Modify: `src/styles.css`, `src/components/ComboRow.tsx`, `src/pages/Training.tsx`, `src/pages/Home.tsx`
- Test: `tests/e2e/buttons.spec.ts` (novo), `tests/theme.test.ts`

**Interfaces:**
- Produces: classes `btn`, `btn--primary`, `btn--secondary` (com `aria-pressed='true'` ligado). `.learn`, `.toggle` e `.continue` saem.

- [ ] **Step 1: Testes que falham**
  - `tests/theme.test.ts` › `texto dos botões tem AA`: `--asphalt` sobre `--sign` ≥ 4.5 e `--text` sobre `--panel-2` ≥ 4.5.
  - `tests/e2e/buttons.spec.ts`:
    - `botões de ação são do sistema novo`: em Combos (Ryu) e Treino, todo botão com nome `Treinar`, `Marcar como aprendido`,
      `Estou do lado direito`, `Pausar leitura` tem classe `btn`, `background-image` `none` e `box-shadow` contendo `0px 4px 0px`.
    - `ligado muda de cor`: depois de clicar `Pausar leitura`, o `background-color` dele difere do de `Estou do lado direito`.
    - `continuar é o principal`: com histórico, `Continuar com Ryu` tem `btn--primary`.
    - `hover sobe e movimento reduzido não`: hover em `Treinar` → `transform` diferente de `none`; com `reducedMotion: 'reduce'` → `none`.
    - `alto contraste mantém borda dos botões`: `forced-colors` → `border-style` de `.btn` diferente de `none`.
- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar** `.btn` (6 px de raio, fonte display, base `0 4px 0` com a cor escurecida via `color-mix(... black)`),
  hover `translateY(-1px)` + clarear, `:active` `translateY(3px)` com base `0 1px 0`; `--primary` amarelo/texto escuro;
  `--secondary` `--panel-2` com borda `--line` → ligado em `--sign`. Seletor Setas/Números no mesmo estilo (trilho escuro, ativo primário).
  Trocar `className` em ComboRow (`Treinar`, `Marcar como aprendido`), Training (toggles e `Marcar como aprendido`), Home (`continue`).
- [ ] **Step 4: Rodar e ver passar** (vitest + e2e inteira).
- [ ] **Step 5: Commit** — `feat(visual): botões de ação chapados com base que afunda`.

### Task 2: Teclas dos comandos

**Files:**
- Modify: `src/styles.css`, `src/components/InputLog.tsx`
- Test: `tests/e2e/buttons.spec.ts`

**Interfaces:**
- Consumes: classes `cap`, `cap--dir`, `cap--btn`, `cap--l|m|h|any`, `cap--punch|kick` de `InputString`.
- Produces: `log__row--new` na primeira linha do histórico.

- [ ] **Step 1: Testes que falham**
  - `teclas sem degradê e com base`: em Combos (Ryu), todo `.cap` tem `background-image` `none` e `box-shadow` contendo `0px 3px 0px`.
  - `força distinguível`: em Controles (glossário com LP, MP, HP), os `background-color` de `.cap--l`, `.cap--m`, `.cap--h` são três valores diferentes.
  - `aperto mais novo afunda`: no Treino, depois de um aperto, a 1ª `.log__row` tem `log__row--new` e seus `.cap` têm `animation-name` `press`
    com duração ≤ 0.15 s; com movimento reduzido, `animation-name` `none`.
- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar** setas chapadas claras com base 3 px; golpes: leve = anel 2 px na cor sobre `--asphalt`,
  médio = cor a 45 % com anel, pesado/qualquer = cor cheia com letra escura; base 3 px na cor escurecida; sem gradientes;
  `.input--large` com base proporcional. `InputLog`: classe `log__row--new` na linha mais nova (key pelo `t`), `@keyframes press` ≤ 150 ms
  só em `no-preference`. Alto contraste: `.cap` com borda `CanvasText`.
- [ ] **Step 4: Rodar e ver passar** (vitest + e2e inteira + `xvfb-run -a npx playwright test tests/e2e/electron.spec.ts`).
- [ ] **Step 5: Commit** — `feat(visual): teclas dos comandos chapadas, força legível e aperto que afunda no treino`.
