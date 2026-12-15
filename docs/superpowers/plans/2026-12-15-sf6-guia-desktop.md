# SF6 Guia (desktop) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Aplicativo desktop (Electron) com configurações de controle, guias de personagens e combos do Street Fighter 6.

**Architecture:** Renderer React+TS empacotado pelo Vite (`base: './'`), carregado por um processo main Electron mínimo sem Node no renderer. Conteúdo em módulos TS tipados em `src/data/`; lógica pura (notação, filtros, progresso) em `src/lib/` testada com Vitest. Interface testada no navegador com Playwright; app Electron testado com Playwright `_electron` sob xvfb.

**Tech Stack:** Electron, React 18, TypeScript, Vite, Vitest, Playwright, electron-builder (alvo Windows NSIS/portable).

**Spec:** `docs/superpowers/specs/2026-12-15-sf6-guia-desktop-design.md`

## Global Constraints
- Jogo: Street Fighter 6. Interface em português do Brasil.
- Nenhuma arte, sprite, vídeo ou logo da Capcom; ícones/diagramas próprios (SVG/CSS).
- Conteúdo não conferido leva `review: true` e a UI mostra "Revisar no Training Mode".
- Cada personagem tem `patch` (versão de referência do jogo).
- Funciona offline: nenhuma requisição de rede em runtime.
- Renderer com `contextIsolation: true`, `nodeIntegration: false`.

## Review Focus
1. `localStorage` corrompido ou ausente → app abre com padrões, sem tela branca. (Task 3: `loadProgress` com JSON inválido)
2. Notação com tokens desconhecidos (`DR`, `xx`, `>`, `~`, `j.`) → exibida como texto, nunca lança erro. (Task 1)
3. Filtro sem resultados → mensagem "Nenhum combo encontrado". (Task 4 e2e)
4. Personagem sem combos → página mostra "Combos em breve". (Task 4 e2e)
5. Conteúdo inconsistente (id duplicado, combo apontando para personagem inexistente, notação vazia) → teste de dados falha. (Task 2)

---

### Task 1: Projeto base + notação de comandos

**Files:** Create `package.json`, `tsconfig.json`, `vite.config.ts`, `index.html`, `src/lib/notation.ts`, `tests/notation.test.ts`, `.gitignore`

**Interfaces — Produces:**
- `type Token = { kind: 'dir'; value: string; arrow: string } | { kind: 'button'; value: string } | { kind: 'sep'; value: string } | { kind: 'text'; value: string }`
- `tokenize(input: string): Token[]`
- `toArrows(input: string): string`

- [ ] Step 1: testes
  - `tokenize('236HP')` → dir `236` (arrow `↓↘→`), button `HP`.
  - `tokenize('2MK > 236LP')` → dir `2`(`↓`), button `MK`, sep `>`, dir `236`, button `LP`.
  - `toArrows('623P')` === `'→↓↘ P'`; `toArrows('5LP')` === `'LP'` (5 = neutro, omitido).
  - `toArrows('j.HK')` === `'j.HK'`; `tokenize('DR')` é `text`; `tokenize('')` → `[]`; nunca lança.
  - Botões reconhecidos: `LP MP HP LK MK HK P K PP KK` e `OD` como texto; `SA1 SA2 SA3 DI DR DP` como texto.
- [ ] Step 2: rodar `npx vitest run tests/notation.test.ts` → FAIL
- [ ] Step 3: implementar; mapa numpad `1↙ 2↓ 3↘ 4← 6→ 7↖ 8↑ 9↗`; `[4]` (segurar) vira `[←]`.
- [ ] Step 4: `npx vitest run` → PASS
- [ ] Step 5: commit

### Task 2: Modelo de dados + conteúdo

**Files:** Create `src/data/types.ts`, `src/data/characters/*.ts`, `src/data/characters/index.ts`, `src/data/devices.ts`, `tests/data.test.ts`

**Interfaces — Produces:**
- `type Difficulty = 1|2|3`, `type Resource = 'nenhum'|'drive'|'super'`
- `interface Move { name: string; input: string; note?: string }`
- `interface Combo { id: string; name: string; input: string; difficulty: Difficulty; resource: Resource; damage?: number; tip: string; review?: boolean }`
- `interface Character { id: string; name: string; archetype: string; difficulty: Difficulty; color: string; patch: string; summary: string; strengths: string[]; weaknesses: string[]; specials: Move[]; keyMoves: Move[]; gamePlan: string[]; combos: Combo[]; review?: boolean }`
- `characters: Character[]`, `getCharacter(id: string): Character | undefined`, `allCombos(): Array<Combo & { characterId: string }>`
- `interface DeviceGuide { id: 'teclado'|'controle'|'hitbox'; name: string; intro: string; layout: { key: string; action: string }[]; settings: { label: string; value: string; why: string }[]; tips: string[] }`, `devices: DeviceGuide[]`
- Conteúdo extra em `devices.ts`: `controlTypes` (Clássico x Moderno), `glossary` de notação.

- [ ] Step 1: testes de integridade: ids de personagens únicos; ids de combos únicos globalmente; todo combo com `input` não vazio e `tokenize` sem tokens só-texto vazios; todo personagem com ≥1 especial e `patch`; 3 devices com ids `teclado`,`controle`,`hitbox`; elenco contém pelo menos os 18 personagens de lançamento.
- [ ] Step 2: rodar → FAIL
- [ ] Step 3: escrever tipos e conteúdo. Elenco: base (18) + Ano 1 (Rashid, A.K.I., Ed, Akuma) + Ano 2 (M. Bison, Terry, Mai, Elena) + Ano 3 (Sagat, C. Viper, Alex, Ingrid). Personagens principais com combos; demais com especiais e plano, `review: true` onde houver dúvida.
- [ ] Step 4: `npx vitest run` → PASS
- [ ] Step 5: commit

### Task 3: Filtros e progresso local

**Files:** Create `src/lib/filters.ts`, `src/lib/progress.ts`, `tests/filters.test.ts`, `tests/progress.test.ts`

**Interfaces — Produces:**
- `interface ComboFilter { characterId?: string; difficulty?: Difficulty; resource?: Resource; onlyPending?: boolean }`
- `filterCombos(combos: Array<Combo & {characterId: string}>, f: ComboFilter, learned?: Set<string>): Array<...>`
- `interface Progress { learned: string[]; notation: 'arrows'|'numpad' }`
- `loadProgress(storage: Pick<Storage,'getItem'>): Progress` (chave `sf6guia:progress`), `saveProgress(storage, p)`, `toggleLearned(p, comboId): Progress`

- [ ] Step 1: testes: filtro por personagem/dificuldade/recurso combinados; `onlyPending` exclui aprendidos; filtro vazio retorna tudo. `loadProgress` com `null`, `'{{'`, `'{"learned":5}'` → padrão `{learned:[], notation:'arrows'}`; `toggleLearned` adiciona/remove sem duplicar.
- [ ] Step 2: FAIL → Step 3: implementar → Step 4: PASS → Step 5: commit

### Task 4: Interface (React)

**Files:** Create `src/main.tsx`, `src/App.tsx`, `src/styles.css`, `src/components/*.tsx`, `src/pages/{Home,Settings,Characters,CharacterDetail,Combos}.tsx`, `tests/e2e/ui.spec.ts`, `playwright.config.ts`

**Interfaces — Consumes:** Tasks 1–3. Navegação por estado (`{page, characterId?}`), sem roteador.

- [ ] Step 1: e2e (Vite preview): abre Início com 3 atalhos; Configurações mostra abas Teclado/Controle/Hitbox e troca conteúdo; Personagens lista ≥18 cards, busca "ryu" filtra; abrir Ryu mostra especiais e combos; alternar notação muda `↓↘→` para `236`; marcar combo como aprendido persiste após reload; filtro impossível mostra "Nenhum combo encontrado"; personagem sem combos mostra "Combos em breve"; `localStorage` corrompido não quebra a abertura.
- [ ] Step 2: FAIL → Step 3: implementar (skill frontend-design) → Step 4: PASS → Step 5: commit

### Task 5: Electron + empacotamento

**Files:** Create `electron/main.cjs`, `tests/e2e/electron.spec.ts`, `README.md`; Modify `package.json` (scripts `dev`, `build`, `start`, `dist:win`, campo `build` do electron-builder)

- [ ] Step 1: teste `_electron.launch({ args: ['.'] })` → janela com título "SF6 Guia" e texto "Personagens".
- [ ] Step 2: FAIL → Step 3: main com `BrowserWindow` 1280×800, `contextIsolation`, carrega `dist/index.html`, bloqueia navegação externa (abre no navegador do sistema). → Step 4: `xvfb-run npx playwright test tests/e2e/electron.spec.ts` PASS
- [ ] Step 5: README (instalar, rodar, gerar .exe, como editar conteúdo) e commit
