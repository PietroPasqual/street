import type { Step } from './combo';
import type { Button, Entry } from './types';

export type StepStatus = 'pending' | 'ok' | 'fail' | 'skip';

export interface Verdict {
  steps: { status: StepStatus; reason?: string }[];
  done: boolean;
  success: boolean;
  /** Momento do primeiro golpe da tentativa avaliada (para contar acertos). */
  startedAt?: number;
}

export const NEXT_HIT_MS = 900;
export const CHARGE_MS = 600;
const MOTION_MS_PER_DIGIT = 150;
const MOTION_MIN_MS = 250;
const SPIN_MS = 600;

const ARROW: Record<number, string> = { 1: '↙', 2: '↓', 3: '↘', 4: '←', 5: '•', 6: '→', 7: '↖', 8: '↑', 9: '↗' };
const arrows = (digits: string) => [...digits].map((d) => ARROW[Number(d)] ?? d).join('');

const PUNCHES: Button[] = ['LP', 'MP', 'HP'];
const KICKS: Button[] = ['LK', 'MK', 'HK'];

/** Pares que o jogo lê como mecânica: agarrão, Drive Parry e Drive Impact. */
const SYSTEM_PAIRS: Button[][] = [['LP', 'LK'], ['MP', 'MK'], ['HP', 'HK']];
const hasPair = (press: Button[], pair: Button[]) => pair.every((b) => press.includes(b));

function buttonsMatch(req: string, press: Button[]): boolean {
  const generic = /^(P{1,3}|K{1,3})$/.exec(req);
  if (generic) {
    const pool = req[0] === 'P' ? PUNCHES : KICKS;
    return press.filter((b) => pool.includes(b)).length >= req.length;
  }
  if (!press.includes(req as Button)) return false;
  // LP+LK é agarrão, não LP: o jogo não sai com o golpe pedido
  return !SYSTEM_PAIRS.some((pair) => pair.includes(req as Button) && hasPair(press, pair));
}

type Point = { t: number; dir: number };

function timeline(entries: Entry[]): Point[] {
  const out: Point[] = [{ t: -Infinity, dir: 5 }];
  for (const e of entries) if (e.dir !== out[out.length - 1].dir) out.push({ t: e.t, dir: e.dir });
  return out;
}

function dirAt(line: Point[], t: number): number {
  let dir = 5;
  for (const p of line) {
    if (p.t > t) break;
    dir = p.dir;
  }
  return dir;
}

/** Direções vistas entre `from` e `to`, incluindo a que estava segurada em `from`. */
function dirsBetween(line: Point[], from: number, to: number): number[] {
  const out = [dirAt(line, from)];
  for (const p of line) if (p.t > from && p.t <= to) out.push(p.dir);
  return out;
}

const SINGLE: Record<string, number[]> = { '2': [1, 2, 3], '8': [7, 8, 9] };

/** Atalhos que o jogo aceita além do movimento escrito. */
const SHORTCUTS: Record<string, string[]> = { '623': ['323'], '421': ['121'] };

/**
 * Em movimentos sem dígito repetido, ↓ aceita ↙/↘ e ↑ aceita ↖/↗ (no teclado, 6,3,6,3 é um Shoryuken).
 * Movimentos como 22 continuam exatos.
 */
function digitMatcher(motion: string): (d: number, digit: string) => boolean {
  const lenient = new Set(motion).size === motion.length;
  return (d, digit) => (lenient && SINGLE[digit] ? SINGLE[digit].includes(d) : d === Number(digit));
}

/** Retorna null se o movimento está certo, ou o motivo do erro. */
function checkMotion(motion: string, line: Point[], t: number): string | null {
  if (!motion) return null;
  if (motion === '5') return [1, 2, 3].includes(dirAt(line, t)) ? 'Esse golpe é em pé: solte o ↓.' : null;

  if (motion === '360' || motion === '720') {
    const window = motion === '360' ? SPIN_MS : SPIN_MS * 2;
    const need = motion === '360' ? 1 : 2;
    const seen = { 2: 0, 4: 0, 6: 0, 8: 0 } as Record<number, number>;
    const covers: Record<number, number[]> = { 1: [2, 4], 2: [2], 3: [2, 6], 4: [4], 6: [6], 7: [4, 8], 8: [8], 9: [6, 8] };
    for (const d of dirsBetween(line, t - window, t)) for (const c of covers[d] ?? []) seen[c] += 1;
    return Object.values(seen).every((n) => n >= need) ? null : 'Giro incompleto: passe por todas as direções.';
  }

  const charge = /^\[(\d)\](\d+)$/.exec(motion);
  if (charge) {
    const [, hold, rest] = charge;
    const holdSet = SINGLE[hold] ?? (hold === '4' ? [1, 4, 7] : [Number(hold)]);
    let end = -1;
    let start = -1;
    for (let i = line.length - 1; i >= 0; i--) {
      const p = line[i];
      if (p.t > t) continue;
      if (holdSet.includes(p.dir)) {
        if (end < 0) end = i + 1 < line.length ? Math.min(line[i + 1].t, t) : t;
        start = p.t;
      } else if (end >= 0) break;
    }
    if (end < 0) return `Faltou a carga: segure ${arrows(hold)}.`;
    if (end < t - MOTION_MIN_MS) return `A carga acabou cedo demais antes do botão.`;
    if (end - start < CHARGE_MS) return `Carga curta: segure ${arrows(hold)} por mais tempo (${Math.round(end - start)} ms).`;
    const after = dirsBetween(line, end, t);
    return containsInOrder(after, rest, digitMatcher(rest)) === rest.length ? null : `Faltou ${arrows(rest)} depois da carga.`;
  }

  if (motion.length === 1) {
    const ok = SINGLE[motion] ?? [Number(motion)];
    const now = dirAt(line, t);
    return ok.includes(now) ? null : `Direção errada: esperado ${arrows(motion)}, veio ${arrows(String(now))}.`;
  }

  const window = Math.max(MOTION_MIN_MS, motion.length * MOTION_MS_PER_DIGIT);
  const seen = dirsBetween(line, t - window, t);
  const matched = containsInOrder(seen, motion, digitMatcher(motion));
  if (matched === motion.length) return null;
  for (const alt of SHORTCUTS[motion] ?? []) if (containsInOrder(seen, alt, digitMatcher(alt)) === alt.length) return null;
  return `Faltou ${arrows(motion[matched])} no movimento ${arrows(motion)}.`;
}

/** Quantos dígitos de `motion` aparecem em ordem em `dirs`. */
function containsInOrder(dirs: number[], motion: string, match: (d: number, digit: string) => boolean): number {
  let i = 0;
  for (const d of dirs) if (i < motion.length && match(d, motion[i])) i++;
  return i;
}

/** O que cada mecânica não verificada aperta; esses apertos são engolidos sem erro. */
const MECHANIC_PRESS: Record<string, Button[]> = { DR: ['MP', 'MK'], DRC: ['MP', 'MK'], DP: ['MP', 'MK'], DI: ['HP', 'HK'] };

function evaluate(step: Step, press: Entry, line: Point[]): string | null {
  if (!buttonsMatch(step.buttons, press.press)) {
    return `Botão errado: esperado ${step.buttons}, veio ${press.press.join('+')}.`;
  }
  return checkMotion(step.motion, line, press.t);
}

/** Avalia a tentativa mais recente do combo a partir do histórico de inputs. */
export function judge(steps: Step[], entries: Entry[], now?: number): Verdict {
  const pending: Verdict = { steps: steps.map(() => ({ status: 'pending' })), done: false, success: false };
  const first = steps.findIndex((s) => s.verifiable);
  if (first < 0) return { steps: steps.map(() => ({ status: 'skip' })), done: true, success: false };

  const line = timeline(entries);
  const presses = entries.filter((e) => e.press.length > 0);
  let verdict = pending;

  let k = 0;
  while (k < presses.length) {
    // Uma tentativa começa num aperto que acerta o primeiro passo verificável.
    const startWhy = evaluate(steps[first], presses[k], line);
    if (startWhy !== null) {
      // Botão certo com movimento errado conta como tentativa falha; outros apertos são ignorados.
      if (buttonsMatch(steps[first].buttons, presses[k].press)) {
        const failedStart: Verdict['steps'] = steps.map((_, i) =>
          i < first ? { status: 'skip' } : i === first ? { status: 'fail', reason: startWhy } : { status: 'pending' },
        );
        verdict = { steps: failedStart, done: true, success: false, startedAt: presses[k].t };
      }
      k++;
      continue;
    }
    const result: Verdict['steps'] = steps.map((_, i) => (i <= first ? { status: i === first ? 'ok' : 'skip' } : { status: 'pending' }));
    const startedAt = presses[k].t;
    let lastT = presses[k].t;
    let i = first + 1;
    k++;
    let failed = false;
    /** Motivo do último aperto engolido depois de um passo não verificado. */
    let swallowedWhy: string | null = null;
    let mechanicSeen = false;
    while (i < steps.length) {
      const step = steps[i];
      if (!step.verifiable) { result[i] = { status: 'skip' }; i++; continue; }
      const skipped = steps[i - 1].verifiable ? null : steps[i - 1];
      if (k >= presses.length) break;
      const press = presses[k];
      if (press.t - lastT > NEXT_HIT_MS) {
        result[i] = { status: 'fail', reason: swallowedWhy ?? `Demorou demais entre os golpes (${Math.round(press.t - lastT)} ms).` };
        failed = true;
        break;
      }
      if (skipped) {
        const mech = MECHANIC_PRESS[skipped.label];
        // o aperto da própria mecânica (MP+MK do Drive Rush...) é engolido uma vez
        if (mech && !mechanicSeen && hasPair(press.press, mech)) {
          mechanicSeen = true;
          lastT = press.t;
          k++;
          continue;
        }
      }
      const why = evaluate(step, press, line);
      // mecânica sem aperto conhecido (SA, golpe aéreo...): engole o que não encaixa, guardando o motivo
      if (why && skipped && !MECHANIC_PRESS[skipped.label]) {
        swallowedWhy = why;
        lastT = press.t;
        k++;
        continue;
      }
      k++;
      lastT = press.t;
      if (why) { result[i] = { status: 'fail', reason: why }; failed = true; break; }
      result[i] = { status: 'ok' };
      swallowedWhy = null;
      mechanicSeen = false;
      i++;
    }
    if (!failed && i < steps.length && now !== undefined && now - lastT > NEXT_HIT_MS) {
      result[i] = { status: 'fail', reason: swallowedWhy ?? 'Demorou demais: o próximo golpe não veio.' };
      failed = true;
    }
    const complete = result.every((s) => s.status === 'ok' || s.status === 'skip');
    verdict = { steps: result, done: failed || complete, success: complete, startedAt };
  }
  return verdict;
}
