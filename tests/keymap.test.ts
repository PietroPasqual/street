import { createRequire } from 'node:module';
import { describe, expect, it } from 'vitest';

const require = createRequire(import.meta.url);
const { toDomCode, KEYCODES } = require('../electron/keymap.cjs');

describe('keymap do leitor global', () => {
  it('traduz códigos do hook para os nomes do navegador', () => {
    expect(toDomCode(KEYCODES.A)).toBe('KeyA');
    expect(toDomCode(KEYCODES.Space)).toBe('Space');
    expect(toDomCode(KEYCODES['1'])).toBe('Digit1');
    expect(toDomCode(KEYCODES.Semicolon)).toBe('Semicolon');
    expect(toDomCode(KEYCODES.Ctrl)).toBe('ControlLeft');
    expect(toDomCode(KEYCODES.F2)).toBe('F2');
  });

  it('devolve null para código desconhecido', () => {
    expect(toDomCode(999999)).toBeNull();
  });
});
