# Treino com leitura de inputs — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Tela Treino que lê teclado/controle/hitbox em paralelo ao SF6 e avalia o combo escolhido passo a passo.

**Architecture:** Núcleo puro em `src/lib/input/` (direção numpad com SOCD e lado, gravador de histórico, parser de combo, avaliador). Fontes: teclado via eventos DOM (janela em foco/navegador) e via `uiohook-napi` no processo main repassado por IPC (jogo em foco); gamepad/hitbox via `navigator.getGamepads()`. Ligações (bindings) calibradas e salvas em localStorage.

**Tech Stack:** o do app + `uiohook-napi`.

**Spec:** `docs/superpowers/specs/2026-12-15-treino-inputs-design.md`

## Global Constraints
- Tolerâncias: movimento ≤ 250 ms antes do botão; próximo golpe ≤ 900 ms; botões juntos ≤ 50 ms; carga ≥ 600 ms; tentativa reinicia após 1500 ms parado.
- SOCD do leitor: esquerda+direita = neutro; cima+baixo = cima.
- Hook global só ativo na tela Treino e só repassa teclas calibradas.
- Passos com DR/DI/DP/SA/CA/j./PC/CH: status `skip` ("não verificado"), não reprovam.
- Nada de leitura de memória do jogo.

## Review Focus
1. Lado direito: com `facingRight=false`, `236` é ↓↙← no teclado → teste no Task 1.
2. Esquerda+direita juntos → neutro (não "frente") → Task 1.
3. Combo com token não verificável (ex.: `DR`) → passo `skip`, resto avaliado → Task 2.
4. Binding salvo corrompido → padrão de teclado, sem quebrar → Task 3.
5. Gamepad desconectado no meio → sem exceção, entradas soltas → Task 3.

---

### Task 1: Direção e histórico
**Files:** `src/lib/input/types.ts`, `src/lib/input/direction.ts`, `src/lib/input/recorder.ts`, `tests/input-direction.test.ts`
**Produces:**
- `type Button = 'LP'|'MP'|'HP'|'LK'|'MK'|'HK'`; `type Dir = 'up'|'down'|'left'|'right'`; `type Control = Button | Dir | 'side' | 'pause'`
- `interface InputEvent { t: number; control: Control; down: boolean }`
- `numpad(held: ReadonlySet<Dir>, facingRight: boolean): number` (1–9)
- `class Recorder { feed(e: InputEvent): void; entries(): Entry[]; reset(): void }`; `interface Entry { t: number; dir: number; press: Button[] }` — nova entrada quando o numpad muda ou há botões pressionados (botões dentro de 50 ms se agrupam na mesma entrada).
- [ ] testes: SOCD (L+R=5, U+D=8, L+R+D=2), lado direito inverte 4/6, Recorder grava `2,3,6+HP` para ↓,↘,→+HP e agrupa LP+LK em 30 ms.
- [ ] RED → implementar → GREEN → commit

### Task 2: Parser e avaliador de combo
**Files:** `src/lib/input/combo.ts`, `src/lib/input/judge.ts`, `tests/input-judge.test.ts`
**Consumes:** `tokenize` (notation), Entry/Button.
**Produces:**
- `interface Step { label: string; motion: string; buttons: string; verifiable: boolean }` ; `parseCombo(input: string): Step[]` (um passo por botão/ação; `2LK ~ 2LP > 214LK` → 3 passos)
- `type StepStatus = 'pending'|'ok'|'fail'|'skip'`; `interface Verdict { steps: { status: StepStatus; reason?: string }[]; done: boolean; success: boolean }`
- `judge(steps: Step[], entries: Entry[]): Verdict`
- [ ] testes: `2MK > 236HP` certo → success; sem o 3 → fail no passo 2 com motivo citando ↘; MP no lugar de HP → "esperado HP, veio MP"; 1000 ms entre golpes → "demorou"; `[4]6P` com 700 ms de trás → ok, com 200 ms → fail "carga curta"; `PP` exige dois socos; `DR` vira skip; `2MK` aceita 1/2/3.
- [ ] RED → implementar → GREEN → commit

### Task 3: Fontes de input, calibração e ponte Electron
**Files:** `src/lib/input/bindings.ts`, `src/lib/input/gamepad.ts`, `electron/keymap.cjs`, `electron/preload.cjs`, modify `electron/main.cjs`, tests `tests/input-bindings.test.ts`, `tests/keymap.test.ts`, modify `tests/e2e/electron.spec.ts`
**Produces:**
- `type Binding = { kind: 'key'; code: string } | { kind: 'pad'; index: number } | { kind: 'axis'; axis: number; sign: 1 | -1 }`
- `type Bindings = Partial<Record<Control, Binding[]>>`; `DEFAULT_KEYBOARD: Bindings` (layout do guia: A S D Espaço, U I O, J K L, F2 lado, F4 pausa); `loadBindings(storage)`, `saveBindings(storage, b)` (chave `sf6guia:bindings`)
- `controlsForKey(code: string, b: Bindings): Control[]`
- `padControls(pad: { buttons: { pressed: boolean }[]; axes: number[] } | null, b: Bindings): Set<Control>`; `diffControls(prev: Set<Control>, next: Set<Control>, t: number): InputEvent[]`
- `electron/keymap.cjs`: `toDomCode(uiohookKeycode: number): string | null`
- preload expõe `window.sf6 = { keyboard: { start(codes: string[]), stop(), onKey(cb: (code, down) => void) }, setCompact(on: boolean) }`
- [ ] testes: binding corrompido → DEFAULT; gamepad null → set vazio; eixo −0.8 com sign −1 → controle ativo; diff gera down/up; keymap A→KeyA, Space→Space; e2e Electron: `window.sf6` existe e `setCompact(true)` deixa a janela alwaysOnTop.
- [ ] RED → implementar → GREEN → commit

### Task 4: Tela Treino
**Files:** `src/pages/Training.tsx`, `src/components/InputLog.tsx`, `src/lib/input/useInputs.ts`, modify `src/state.tsx`, `src/components/Sidebar.tsx`, `src/App.tsx`, `src/styles.css`, `tests/e2e/training.spec.ts`
- [ ] e2e (navegador, teclado DOM, bindings padrão): nav "Treino"; escolher Ryu "Poke com Hadoken"; teclar S+J... sequência certa → "Acertou" e sequência 1; sequência sem ↘ → passo 2 vermelho com motivo; "Estou do lado direito" inverte; calibrar LP para tecla Z e usar; "Pausar leitura" ignora teclas.
- [ ] RED → implementar → GREEN → commit
