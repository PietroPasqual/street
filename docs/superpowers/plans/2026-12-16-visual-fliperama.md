# Visual "fliperama de rua à noite" Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Dar ao app o tema "fliperama de rua à noite" sem piorar leitura, navegação nem o uso durante o treino.

**Architecture:** Reestilização em CSS (tokens em `:root`, texturas por gradiente/SVG em data URI, `clip-path` para chanfros, animações CSS)
mais pequenos ajustes de componentes: progresso no Início (com o último personagem visto salvo em `Progress`), progresso por
lutador nos cards, banner do lutador e placar do Treino com barra até 10.

**Tech Stack:** React 19, TypeScript, CSS puro, Vitest, Playwright. Sem dependências novas.

**Spec:** `docs/superpowers/specs/2026-12-16-visual-fliperama-design.md`

## Global Constraints
- Sem arte, foto, sprite ou logo da Capcom; estilo só com cor, tipografia, forma e movimento.
- Texto mantém WCAG AA: `--text` e `--muted` com contraste ≥ 4.5:1 sobre `--asphalt` e `--panel`.
- Animações de interação ≤ 250 ms; o laço do ↓↘→ P do Início pode ser lento; tudo desligado com `prefers-reduced-motion: reduce`.
- Navegação e textos onde estão; tamanhos de texto iguais ou maiores; nomes acessíveis atuais preservados (os e2e dependem deles).
- Nada pisca no Treino além do resultado da tentativa; janela compacta (620×340) continua limpa.
- Sem dependências novas; CSP atual (`style-src 'self' 'unsafe-inline'`, `img-src 'self' data:`, `font-src 'self' data:`).

## Review Focus
- Janela estreita (≤ 900 px, layout de barra no topo): chanfros, banner e cards não podem cortar texto nem estourar a largura.
- Janela compacta do Treino (620×340): placar e barra cabem sem rolar até os passos.
- Navegação por teclado: foco visível (anel amarelo) em todo botão/card, inclusive com `clip-path` (o anel não pode ser cortado).
- Windows em alto contraste (`forced-colors: active`): botões e cards continuam com borda visível.
- Lutador sem combos (Lily): card e página sem barra de progresso quebrada ("0/0").

Cada item acima vira teste ou checagem no task dono (indicado lá).

---

### Task 1: Base do tema

**Files:**
- Modify: `src/styles.css`, `src/components/Sidebar.tsx` (só marcação da marca, se preciso)
- Test: `tests/theme.test.ts`, `tests/e2e/theme.spec.ts`

**Interfaces:**
- Produces: tokens CSS usados pelos tasks seguintes — `--asphalt`, `--panel`, `--panel-2`, `--line`, `--text`, `--muted`, `--sign`,
  `--punch`, `--kick`, `--good`, `--bad`, `--neon-a` (magenta), `--neon-b` (ciano), `--chamfer` (tamanho do chanfro);
  classe utilitária `.panel` (painel chanfrado com sombra) e `.chamfer` (só o recorte).

- [ ] **Step 1: Testes que falham**
  - `tests/theme.test.ts` → `it('texto tem contraste AA sobre os fundos')`: lê `src/styles.css`, extrai de `:root` os hex de
    `--text`, `--muted`, `--asphalt`, `--panel`; espera razão de contraste WCAG ≥ 4.5 para os 4 pares.
    `it('define os tokens do tema')`: `--neon-a`, `--neon-b`, `--chamfer` existem em `:root`.
  - `tests/e2e/theme.spec.ts`:
    - `foco visível em card chanfrado`: Tab até o primeiro card de `Elenco`; `outline-style` computado ≠ `none` no elemento focado ou num ancestral sem `clip-path`.
    - `movimento reduzido desliga animações`: `page.emulateMedia({ reducedMotion: 'reduce' })`; em todo elemento, `animation-name` é `none` ou `animation-duration` ≤ 0.01s.
    - `alto contraste mantém bordas`: `page.emulateMedia({ forcedColors: 'active' })`; o primeiro `.tile` tem `border-style` ≠ `none`.
- [ ] **Step 2: Rodar e ver falhar** — `npx vitest run tests/theme.test.ts`; `xvfb-run -a npx playwright test tests/e2e/theme.spec.ts --trace off`.
- [ ] **Step 3: Implementar o tema em `src/styles.css`**
  - Fundo: asfalto com ruído SVG (data URI, opacidade baixa) + dois brilhos radiais neon fixos nos cantos (`background-attachment: fixed`).
  - Painéis/cards/combos/board/tabelas: `.panel` com `clip-path: polygon(...)` chanfrando dois cantos opostos, gradiente leve e sombra.
    O anel de foco vai num wrapper ou com `filter: drop-shadow` para não ser cortado pelo `clip-path`.
  - `.cap--btn`: volume de botão de fliperama (gradiente radial + sombra interna + leve "afundar" em `:active`), cores soco/chute mantidas.
  - Sidebar: barra luminosa no item atual; marca com brilho.
  - `@media (prefers-reduced-motion: reduce)` zera animações/transições; `@media (forced-colors: active)` devolve bordas sólidas.
- [ ] **Step 4: Rodar e ver passar** — os dois comandos do Step 2 e a suíte e2e inteira (`xvfb-run -a npx playwright test --trace off`).
- [ ] **Step 5: Conferir telas** a 1280×800 e 820×700 (Início, Personagens, Ryu, Combos, Controles, Treino) por screenshot; nada cortado.
- [ ] **Step 6: Commit** — `feat(visual): tema fliperama de rua à noite (fundo, painéis chanfrados, botões com volume)`.

### Task 2: Início com sequência acesa e progresso

**Files:**
- Modify: `src/lib/progress.ts`, `src/App.tsx`, `src/pages/Home.tsx`, `src/styles.css`
- Test: `tests/progress.test.ts`, `tests/e2e/home.spec.ts`

**Interfaces:**
- Consumes: tokens e `.panel` do Task 1.
- Produces: `Progress.lastCharacter?: string`; `withLastCharacter(p: Progress, id: string): Progress` em `progress.ts`.
  `App.go('personagem', id)` grava `lastCharacter`.

- [ ] **Step 1: Testes que falham**
  - `tests/progress.test.ts`: `lê lastCharacter válido` (`{"learned":[],"notation":"arrows","lastCharacter":"ryu"}` → igual);
    `ignora lastCharacter de tipo errado` (`"lastCharacter":5` → objeto sem a chave, demais campos preservados);
    `withLastCharacter troca só o último personagem`.
  - `tests/e2e/home.spec.ts`:
    - `mostra o progresso de combos`: marcar 1 combo em Combos; no Início, texto `1 de 59 combos aprendidos` (usar o total real via regex `/1 de \d+ combos aprendidos/`) e um `progressbar` com nome `Combos aprendidos` e `aria-valuenow="1"`.
    - `continua do último personagem`: abrir Ryu, voltar ao Início; botão `Continuar com Ryu` leva ao h1 `Ryu`; após `page.reload()` o botão continua.
    - `sem histórico não há botão de continuar`: com `localStorage` limpo, nenhum botão `/^Continuar com/`.
    - Os 3 atalhos atuais (`Configurar meu controle`, `Escolher personagem`, `Treinar combos`) continuam.
- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar** — `loadProgress` aceita `lastCharacter` string não vazia (descarta só esse campo se inválido);
  `withLastCharacter`; `go` grava ao abrir personagem. No Início: hero com ↓, ↘, →, P acendendo em sequência
  (laço ~2,4 s, `animation-delay` escalonado, cada passo com brilho neon), painel de progresso (`role="progressbar"`,
  `aria-label="Combos aprendidos"`, `aria-valuemin=0`, `aria-valuemax=total`) e o botão `Continuar com <nome>` quando houver histórico.
  O personagem inexistente (id antigo) não mostra o botão.
- [ ] **Step 4: Rodar e ver passar** (vitest + e2e inteira).
- [ ] **Step 5: Commit** — `feat(visual): início com sequência acesa, progresso e continuar do último personagem`.

### Task 3: Cards de personagem e banner do lutador

**Files:**
- Modify: `src/pages/Characters.tsx`, `src/pages/CharacterDetail.tsx`, `src/styles.css`
- Test: `tests/e2e/characters-look.spec.ts`

**Interfaces:**
- Consumes: `useApp().learned`, `Character.combos`, `Character.color`, tokens do Task 1.

- [ ] **Step 1: Testes que falham** (`tests/e2e/characters-look.spec.ts`)
  - `card mostra progresso de combos`: marcar 1 combo do Ryu; no Elenco, o card `/^Ryu/` contém `/1\/\d+ combos/`.
  - `lutador sem combos não mostra progresso`: o card `/^Lily/` não contém `combos` nem `0/0`.
  - `banner do lutador`: na página do Ryu, `.detail__banner` visível contendo o h1 `Ryu`;
    a 820 px de largura, `scrollWidth` do `main` ≤ `clientWidth` (nada estoura).
  - Nomes acessíveis dos cards continuam começando pelo nome do lutador (os testes antigos usam `/^Ryu/`).
- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar** — card mais alto com faixa diagonal na cor do lutador (gradiente linear em ângulo usando `--accent`),
  inicial/nome grande, `n/total combos` com mini-barra quando `combos.length > 0`, hover com leve deslocamento (≤ 150 ms).
  Página do lutador: `.detail__banner` chanfrado no fundo da cor dele (gradiente escuro para legibilidade, contraste AA do nome),
  nome enorme, fatos em "chips"; resto da página nos painéis do tema.
- [ ] **Step 4: Rodar e ver passar** (e2e inteira).
- [ ] **Step 5: Commit** — `feat(visual): cards com faixa e progresso por lutador, banner na página do lutador`.

### Task 4: Placar do Treino

**Files:**
- Modify: `src/pages/Training.tsx`, `src/styles.css`
- Test: `tests/e2e/training.spec.ts`

**Interfaces:**
- Consumes: `streak`, `GOAL` (10) e `tone` já existentes em `Training.tsx`.

- [ ] **Step 1: Teste que falha** — em `acerta o combo e conta a sequência`: depois do 1º acerto, `getByRole('progressbar', { name: 'Rumo aos 10 seguidos' })`
  tem `aria-valuenow="1"` e `aria-valuemax="10"`; depois de um erro (teste da diagonal), `aria-valuenow="0"`.
  Novo teste `placar cabe na janela compacta`: viewport 620×340 com a classe `compact` no `<html>`; status, número de seguidos e
  o 1º passo visíveis sem rolar (`boundingBox().y + height ≤ 340`).
- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar** — placar estilo jogo de luta: número de seguidos grande com brilho, barra segmentada de 10
  (`role="progressbar"`, `aria-label="Rumo aos 10 seguidos"`, valor limitado a 10); "Acertou!" entra com animação curta
  (≤ 250 ms, reiniciada a cada nova tentativa via `key={verdict.startedAt}`), erro com tremida leve (≤ 250 ms). Nada em laço.
- [ ] **Step 4: Rodar e ver passar** (e2e inteira + `xvfb-run -a npx playwright test tests/e2e/electron.spec.ts`).
- [ ] **Step 5: Commit** — `feat(visual): placar do treino com barra até 10 e animação do resultado`.
