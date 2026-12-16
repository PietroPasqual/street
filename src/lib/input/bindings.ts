import { BUTTONS, DIRS, type Control, type InputEvent } from './types';

export type Binding =
  | { kind: 'key'; code: string }
  | { kind: 'pad'; index: number }
  | { kind: 'axis'; axis: number; sign: 1 | -1 };

export type Bindings = Partial<Record<Control, Binding[]>>;

export const BINDINGS_KEY = 'sf6guia:bindings';
export const CONTROLS: Control[] = [...DIRS, ...BUTTONS, 'side', 'pause'];
const AXIS_DEADZONE = 0.5;

const key = (code: string): Binding => ({ kind: 'key', code });
const btn = (index: number): Binding => ({ kind: 'pad', index });
const axis = (n: number, sign: 1 | -1): Binding => ({ kind: 'axis', axis: n, sign });

/** Teclado no layout do guia do app + gamepad no mapeamento padrão (XInput). */
export const DEFAULT_BINDINGS: Bindings = {
  up: [key('Space'), key('KeyW'), btn(12), axis(1, -1)],
  down: [key('KeyS'), btn(13), axis(1, 1)],
  left: [key('KeyA'), btn(14), axis(0, -1)],
  right: [key('KeyD'), btn(15), axis(0, 1)],
  LP: [key('KeyU'), btn(2)],
  MP: [key('KeyI'), btn(3)],
  HP: [key('KeyO'), btn(5)],
  LK: [key('KeyJ'), btn(0)],
  MK: [key('KeyK'), btn(1)],
  HK: [key('KeyL'), btn(7)],
  // sem botão de controle: View/Start do controle resetam a posição e abrem o menu no SF6
  side: [key('F2')],
  pause: [key('F4')],
};

function isBinding(x: unknown): x is Binding {
  if (typeof x !== 'object' || x === null) return false;
  const b = x as Record<string, unknown>;
  if (b.kind === 'key') return typeof b.code === 'string' && b.code.length > 0;
  if (b.kind === 'pad') return Number.isInteger(b.index) && (b.index as number) >= 0;
  if (b.kind === 'axis') return Number.isInteger(b.axis) && (b.sign === 1 || b.sign === -1);
  return false;
}

export function loadBindings(storage: Pick<Storage, 'getItem'>): Bindings {
  try {
    const raw = storage.getItem(BINDINGS_KEY);
    if (!raw) return DEFAULT_BINDINGS;
    const data = JSON.parse(raw) as Record<string, unknown>;
    if (typeof data !== 'object' || data === null) return DEFAULT_BINDINGS;
    const out: Bindings = {};
    for (const c of CONTROLS) {
      const list = data[c];
      if (list === undefined) continue;
      if (!Array.isArray(list) || !list.every(isBinding)) return DEFAULT_BINDINGS;
      out[c] = list;
    }
    return out;
  } catch {
    return DEFAULT_BINDINGS;
  }
}

export function saveBindings(storage: Pick<Storage, 'setItem'>, b: Bindings): void {
  try {
    storage.setItem(BINDINGS_KEY, JSON.stringify(b));
  } catch {
    // sem espaço ou bloqueado: a calibração vale só nesta sessão
  }
}

const family = (b: Binding) => (b.kind === 'key' ? 'key' : 'pad');

/** Troca a ligação de um controle, mantendo as da outra família (teclado x gamepad). */
export function setBinding(b: Bindings, control: Control, binding: Binding): Bindings {
  const keep = (b[control] ?? []).filter((x) => family(x) !== family(binding));
  const next: Bindings = {};
  for (const c of CONTROLS) {
    const list = c === control ? [binding, ...keep] : b[c];
    if (!list) continue;
    // a mesma tecla/botão não pode comandar dois controles
    next[c] = c === control ? list : list.filter((x) => JSON.stringify(x) !== JSON.stringify(binding));
  }
  return next;
}

export function controlsForKey(code: string, b: Bindings): Control[] {
  return CONTROLS.filter((c) => b[c]?.some((x) => x.kind === 'key' && x.code === code));
}

export function keyCodes(b: Bindings): string[] {
  const codes = new Set<string>();
  for (const c of CONTROLS) for (const x of b[c] ?? []) if (x.kind === 'key') codes.add(x.code);
  return [...codes];
}

export interface PadSnapshot {
  buttons: ReadonlyArray<{ pressed: boolean }>;
  axes: ReadonlyArray<number>;
}

/** Junta vários controles num só: botão apertado em qualquer um conta; em cada eixo fica o valor mais forte. */
export function mergePads(snaps: ReadonlyArray<PadSnapshot>): PadSnapshot | null {
  if (snaps.length === 0) return null;
  const nb = Math.max(...snaps.map((s) => s.buttons.length));
  const na = Math.max(...snaps.map((s) => s.axes.length));
  const buttons = Array.from({ length: nb }, (_, i) => ({ pressed: snaps.some((s) => s.buttons[i]?.pressed === true) }));
  const axes = Array.from({ length: na }, (_, i) =>
    snaps.reduce((best, s) => (Math.abs(s.axes[i] ?? 0) > Math.abs(best) ? (s.axes[i] ?? 0) : best), 0),
  );
  return { buttons, axes };
}

export function padControls(pad: PadSnapshot | null, b: Bindings): Set<Control> {
  const active = new Set<Control>();
  if (!pad) return active;
  for (const c of CONTROLS) {
    for (const x of b[c] ?? []) {
      if (x.kind === 'pad' && pad.buttons[x.index]?.pressed) active.add(c);
      if (x.kind === 'axis' && (pad.axes[x.axis] ?? 0) * x.sign > AXIS_DEADZONE) active.add(c);
    }
  }
  return active;
}

export function diffControls(prev: ReadonlySet<Control>, next: ReadonlySet<Control>, t: number): InputEvent[] {
  const events: InputEvent[] = [];
  for (const c of prev) if (!next.has(c)) events.push({ t, control: c, down: false });
  for (const c of next) if (!prev.has(c)) events.push({ t, control: c, down: true });
  return events;
}

const PAD_NAMES: Record<number, string> = {
  0: 'A/✕', 1: 'B/○', 2: 'X/□', 3: 'Y/△', 4: 'LB/L1', 5: 'RB/R1', 6: 'LT/L2', 7: 'RT/R2',
  8: 'Back/Share', 9: 'Start/Options', 10: 'L3', 11: 'R3', 12: 'D-pad ↑', 13: 'D-pad ↓', 14: 'D-pad ←', 15: 'D-pad →',
};
const KEY_NAMES: Record<string, string> = {
  Space: 'Espaço', ShiftLeft: 'Shift esq.', ShiftRight: 'Shift dir.', ControlLeft: 'Ctrl esq.', ControlRight: 'Ctrl dir.',
  AltLeft: 'Alt', AltRight: 'AltGr', Enter: 'Enter', Tab: 'Tab', Backspace: 'Backspace', CapsLock: 'Caps Lock',
  ArrowUp: 'Seta ↑', ArrowDown: 'Seta ↓', ArrowLeft: 'Seta ←', ArrowRight: 'Seta →',
};

/** Nome curto para mostrar ao jogador, ex.: "W", "Espaço", "Controle: X/□". */
export function bindingLabel(b: Binding): string {
  if (b.kind === 'key') {
    const m = /^(?:Key|Digit)(.)$/.exec(b.code) ?? /^Numpad(\d)$/.exec(b.code);
    if (m) return b.code.startsWith('Numpad') ? `Num ${m[1]}` : m[1];
    return KEY_NAMES[b.code] ?? b.code;
  }
  if (b.kind === 'pad') return `Controle: ${PAD_NAMES[b.index] ?? `botão ${b.index}`}`;
  if (b.axis <= 1) {
    const dir = b.axis === 0 ? (b.sign < 0 ? '←' : '→') : b.sign < 0 ? '↑' : '↓';
    return `Controle: analógico ${dir}`;
  }
  return `Controle: eixo ${b.axis}${b.sign < 0 ? '−' : '+'}`;
}

/** Na calibração: o botão ou eixo do controle que acabou de ser acionado. */
export function padCapture(prev: PadSnapshot | null, next: PadSnapshot | null): Binding | null {
  if (!next) return null;
  for (let i = 0; i < next.buttons.length; i++) {
    if (next.buttons[i]?.pressed && !prev?.buttons[i]?.pressed) return { kind: 'pad', index: i };
  }
  for (let a = 0; a < next.axes.length; a++) {
    const v = next.axes[a] ?? 0;
    const before = prev?.axes[a] ?? 0;
    if (Math.abs(v) > AXIS_DEADZONE && Math.abs(before) <= AXIS_DEADZONE) return { kind: 'axis', axis: a, sign: v < 0 ? -1 : 1 };
  }
  return null;
}
