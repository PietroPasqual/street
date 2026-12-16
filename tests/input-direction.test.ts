import { describe, expect, it } from 'vitest';
import { numpad } from '../src/lib/input/direction';
import { Recorder } from '../src/lib/input/recorder';
import type { Dir, InputEvent } from '../src/lib/input/types';

const held = (...d: Dir[]) => new Set<Dir>(d);

describe('numpad', () => {
  it('converte direções seguradas olhando para a direita', () => {
    expect(numpad(held(), true)).toBe(5);
    expect(numpad(held('down', 'right'), true)).toBe(3);
    expect(numpad(held('left'), true)).toBe(4);
    expect(numpad(held('up', 'right'), true)).toBe(9);
  });

  it('inverte frente e trás do lado direito da tela', () => {
    expect(numpad(held('left'), false)).toBe(6);
    expect(numpad(held('down', 'left'), false)).toBe(3);
    expect(numpad(held('right'), false)).toBe(4);
  });

  it('resolve direções opostas no padrão de torneio', () => {
    expect(numpad(held('left', 'right'), true)).toBe(5);
    expect(numpad(held('up', 'down'), true)).toBe(8);
    expect(numpad(held('left', 'right', 'down'), true)).toBe(2);
  });
});

const ev = (t: number, control: InputEvent['control'], down = true): InputEvent => ({ t, control, down });

describe('Recorder', () => {
  it('grava a meia-lua e o botão', () => {
    const r = new Recorder(true);
    [ev(0, 'down'), ev(20, 'right'), ev(40, 'down', false), ev(60, 'HP')].forEach((e) => r.feed(e));
    expect(r.entries()).toEqual([
      { t: 0, dir: 2, press: [] },
      { t: 20, dir: 3, press: [] },
      { t: 40, dir: 6, press: [] },
      { t: 60, dir: 6, press: ['HP'] },
    ]);
  });

  it('agrupa botões apertados quase juntos', () => {
    const r = new Recorder(true);
    [ev(0, 'LP'), ev(30, 'LK')].forEach((e) => r.feed(e));
    expect(r.entries()).toEqual([{ t: 0, dir: 5, press: ['LP', 'LK'] }]);
  });

  it('separa botões apertados com intervalo', () => {
    const r = new Recorder(true);
    [ev(0, 'LP'), ev(120, 'LP', false), ev(200, 'LP')].forEach((e) => r.feed(e));
    expect(r.entries().map((x) => x.press)).toEqual([['LP'], ['LP']]);
  });

  it('respeita o lado da tela', () => {
    const r = new Recorder(false);
    r.feed(ev(0, 'left'));
    expect(r.entries()[0].dir).toBe(6);
  });

  it('ignora soltar botão e controles de atalho', () => {
    const r = new Recorder(true);
    [ev(0, 'side'), ev(5, 'pause'), ev(10, 'HP', false)].forEach((e) => r.feed(e));
    expect(r.entries()).toEqual([]);
  });

  it('reset limpa o histórico mas mantém o que está segurado', () => {
    const r = new Recorder(true);
    r.feed(ev(0, 'down'));
    r.reset();
    r.feed(ev(50, 'MK'));
    expect(r.entries()).toEqual([{ t: 50, dir: 2, press: ['MK'] }]);
  });
});
