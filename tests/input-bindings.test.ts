import { describe, expect, it } from 'vitest';
import {
  BINDINGS_KEY, DEFAULT_BINDINGS, controlsForKey, diffControls, keyCodes, loadBindings, padControls, saveBindings, setBinding, bindingLabel, padCapture, mergePads,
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

describe('bindingLabel', () => {
  it('nomeia teclas e botões de um jeito legível', () => {
    expect(bindingLabel({ kind: 'key', code: 'KeyW' })).toBe('W');
    expect(bindingLabel({ kind: 'key', code: 'Digit4' })).toBe('4');
    expect(bindingLabel({ kind: 'key', code: 'Space' })).toBe('Espaço');
    expect(bindingLabel({ kind: 'key', code: 'ArrowLeft' })).toBe('Seta ←');
    expect(bindingLabel({ kind: 'key', code: 'Numpad5' })).toBe('Num 5');
    expect(bindingLabel({ kind: 'key', code: 'F2' })).toBe('F2');
    expect(bindingLabel({ kind: 'pad', index: 2 })).toBe('Controle: X/□');
    expect(bindingLabel({ kind: 'pad', index: 14 })).toBe('Controle: D-pad ←');
    expect(bindingLabel({ kind: 'pad', index: 20 })).toBe('Controle: botão 20');
    expect(bindingLabel({ kind: 'axis', axis: 0, sign: -1 })).toBe('Controle: analógico ←');
    expect(bindingLabel({ kind: 'axis', axis: 3, sign: 1 })).toBe('Controle: eixo 3+');
  });
});

describe('padCapture', () => {
  const pad = (pressed: number[], axes: number[] = [0, 0]) => ({
    buttons: Array.from({ length: 16 }, (_, i) => ({ pressed: pressed.includes(i) })),
    axes,
  });

  it('acha o botão recém-apertado', () => {
    expect(padCapture(pad([]), pad([3]))).toEqual({ kind: 'pad', index: 3 });
  });

  it('ignora botões que já estavam apertados', () => {
    expect(padCapture(pad([3]), pad([3]))).toBeNull();
  });

  it('acha um eixo que passou da zona morta', () => {
    expect(padCapture(pad([]), pad([], [0, -0.9]))).toEqual({ kind: 'axis', axis: 1, sign: -1 });
    expect(padCapture(pad([], [0, -0.9]), pad([], [0, -0.9]))).toBeNull();
  });

  it('sem controle, nada', () => {
    expect(padCapture(null, null)).toBeNull();
  });
});

describe('padrões que não brigam com o jogo', () => {
  it('lado e pausa não usam botões do controle (View/Start resetam a posição e abrem o menu no SF6)', () => {
    for (const c of ['side', 'pause'] as Control[]) {
      expect((DEFAULT_BINDINGS[c] ?? []).every((b) => b.kind === 'key')).toBe(true);
    }
  });
});

describe('vários controles', () => {
  it('sem controle não há leitura', () => {
    expect(mergePads([])).toBeNull();
  });
  it('soma os botões e fica com o eixo mais forte', () => {
    const merged = mergePads([pad([], [-0.2, 0]), pad([2], [0.9, 0])])!;
    expect(merged.buttons[2].pressed).toBe(true);
    expect(merged.buttons[3].pressed).toBe(false);
    expect(merged.axes[0]).toBe(0.9);
  });
  it('controles de tamanhos diferentes somam até o maior', () => {
    const small = { buttons: [{ pressed: true }], axes: [0.5] };
    const merged = mergePads([small, pad([16], [0, -1])])!;
    expect(merged.buttons).toHaveLength(17);
    expect(merged.buttons[0].pressed).toBe(true);
    expect(merged.buttons[16].pressed).toBe(true);
    expect(merged.axes).toEqual([0.5, -1]);
  });
});
