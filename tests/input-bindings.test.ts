import { describe, expect, it } from 'vitest';
import {
  BINDINGS_KEY, DEFAULT_BINDINGS, controlsForKey, diffControls, keyCodes, loadBindings, padControls, saveBindings, setBinding,
} from '../src/lib/input/bindings';
import type { Control } from '../src/lib/input/types';

const store = (v: string | null) => ({ getItem: () => v });
const pad = (pressed: number[], axes = [0, 0]) => ({
  buttons: Array.from({ length: 17 }, (_, i) => ({ pressed: pressed.includes(i) })),
  axes,
});

describe('bindings', () => {
  it('teclado padrão segue o guia do app', () => {
    expect(controlsForKey('KeyA', DEFAULT_BINDINGS)).toEqual(['left']);
    expect(controlsForKey('Space', DEFAULT_BINDINGS)).toEqual(['up']);
    expect(controlsForKey('KeyO', DEFAULT_BINDINGS)).toEqual(['HP']);
    expect(controlsForKey('KeyZ', DEFAULT_BINDINGS)).toEqual([]);
  });

  it('usa o padrão quando o salvo está corrompido', () => {
    expect(loadBindings(store('{{'))).toEqual(DEFAULT_BINDINGS);
    expect(loadBindings(store('{"LP":[{"kind":"key"}]}'))).toEqual(DEFAULT_BINDINGS);
    expect(loadBindings(store(null))).toEqual(DEFAULT_BINDINGS);
  });

  it('salva e lê de volta', () => {
    const saved: Record<string, string> = {};
    const b = setBinding(DEFAULT_BINDINGS, 'LP', { kind: 'key', code: 'KeyZ' });
    saveBindings({ setItem: (k, v) => { saved[k] = v; } }, b);
    expect(loadBindings(store(saved[BINDINGS_KEY]))).toEqual(b);
  });

  it('calibrar uma tecla troca só as teclas daquele controle', () => {
    const b = setBinding(DEFAULT_BINDINGS, 'LP', { kind: 'key', code: 'KeyZ' });
    expect(controlsForKey('KeyZ', b)).toEqual(['LP']);
    expect(controlsForKey('KeyU', b)).toEqual([]);
    expect(b.LP?.some((x) => x.kind === 'pad')).toBe(true);
  });

  it('lista as teclas mapeadas para o leitor global', () => {
    expect(keyCodes(DEFAULT_BINDINGS)).toEqual(expect.arrayContaining(['KeyA', 'KeyU', 'Space', 'F2']));
  });
});

describe('gamepad', () => {
  it('sem gamepad não há controles ativos', () => {
    expect(padControls(null, DEFAULT_BINDINGS)).toEqual(new Set());
  });

  it('lê d-pad e botões no mapeamento padrão', () => {
    expect(padControls(pad([13, 15, 5]), DEFAULT_BINDINGS)).toEqual(new Set<Control>(['down', 'right', 'HP']));
  });

  it('lê o analógico com zona morta', () => {
    expect(padControls(pad([], [-0.8, 0.2]), DEFAULT_BINDINGS)).toEqual(new Set<Control>(['left']));
  });

  it('gera eventos de apertar e soltar', () => {
    const events = diffControls(new Set<Control>(['down', 'LP']), new Set<Control>(['down', 'right']), 100);
    expect(events).toEqual(
      expect.arrayContaining([
        { t: 100, control: 'LP', down: false },
        { t: 100, control: 'right', down: true },
      ]),
    );
    expect(events).toHaveLength(2);
  });
});
