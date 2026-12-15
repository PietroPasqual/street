import { describe, expect, it } from 'vitest';
import { tokenize, toArrows } from '../src/lib/notation';

describe('tokenize', () => {
  it('separa direção e botão de um especial', () => {
    expect(tokenize('236HP')).toEqual([
      { kind: 'dir', value: '236', arrow: '↓↘→' },
      { kind: 'button', value: 'HP' },
    ]);
  });

  it('reconhece separadores de combo', () => {
    expect(tokenize('2MK > 236LP')).toEqual([
      { kind: 'dir', value: '2', arrow: '↓' },
      { kind: 'button', value: 'MK' },
      { kind: 'sep', value: '>' },
      { kind: 'dir', value: '236', arrow: '↓↘→' },
      { kind: 'button', value: 'LP' },
    ]);
  });

  it('trata mecânicas do jogo como texto', () => {
    expect(tokenize('DR')).toEqual([{ kind: 'text', value: 'DR' }]);
    expect(tokenize('SA1')).toEqual([{ kind: 'text', value: 'SA1' }]);
  });

  it('entende direção segurada', () => {
    expect(tokenize('[4]6P')).toEqual([
      { kind: 'dir', value: '[4]6', arrow: '[←]→' },
      { kind: 'button', value: 'P' },
    ]);
  });

  it('retorna lista vazia para entrada vazia', () => {
    expect(tokenize('')).toEqual([]);
    expect(tokenize('   ')).toEqual([]);
  });

  it('nunca lança com entradas estranhas', () => {
    for (const s of ['xx', '~', 'j.', '???', '2', 'P', '((', '5', 'DR~DR']) {
      expect(() => tokenize(s)).not.toThrow();
    }
  });
});

describe('toArrows', () => {
  it('converte numpad em setas', () => {
    expect(toArrows('623P')).toBe('→↓↘ P');
  });

  it('omite o neutro 5', () => {
    expect(toArrows('5LP')).toBe('LP');
  });

  it('mantém prefixo de pulo como texto', () => {
    expect(toArrows('j.HK')).toBe('j.HK');
  });

  it('converte um combo inteiro', () => {
    expect(toArrows('2MK > 236LP')).toBe('↓ MK > ↓↘→ LP');
  });
});

describe('giros completos', () => {
  it('reconhece 360 e 720 como giro', () => {
    expect(tokenize('360P')).toEqual([
      { kind: 'dir', value: '360', arrow: '360°' },
      { kind: 'button', value: 'P' },
    ]);
    expect(toArrows('720P')).toBe('720° P');
  });
});

describe('três botões', () => {
  it('reconhece PPP e KKK como um só aperto', () => {
    expect(tokenize('6KKK')).toEqual([
      { kind: 'dir', value: '6', arrow: '→' },
      { kind: 'button', value: 'KKK' },
    ]);
    expect(tokenize('PPP')).toEqual([{ kind: 'button', value: 'PPP' }]);
  });
});
