import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { characters } from '../src/data/characters';

const css = readFileSync(new URL('../src/styles.css', import.meta.url), 'utf8');
const root = /:root\s*\{([^}]*)\}/.exec(css)?.[1] ?? '';
const token = (name: string) => new RegExp(`--${name}:\\s*(#[0-9a-fA-F]{6})`).exec(root)?.[1];

function luminance(hex: string): number {
  const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}
const contrast = (a: string, b: string) => {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
};

const mix = (a: string, b: string, pa: number) =>
  '#' + [1, 3, 5].map((i) => Math.round(parseInt(a.slice(i, i + 2), 16) * pa + parseInt(b.slice(i, i + 2), 16) * (1 - pa)).toString(16).padStart(2, '0')).join('');

describe('tema', () => {
  it('as faixas do banner não tiram o resumo do AA em nenhum lutador', () => {
    const stripe = /--stripe:\s*(\d+)%/.exec(css)?.[1];
    expect(stripe, '--stripe definido em %').toBeTruthy();
    const text = token('text')!;
    for (const c of characters) {
      // fundo mais claro possível sob a faixa: o painel ou o começo do degradê na cor do lutador
      for (const base of [token('panel')!, mix(c.color, token('asphalt')!, 0.34)]) {
        const under = mix(c.color, base, Number(stripe) / 100);
        expect(contrast(text, under), `${c.name} (${c.color})`).toBeGreaterThanOrEqual(4.5);
      }
    }
  });

  it('texto tem contraste AA sobre os fundos', () => {
    for (const fg of ['text', 'muted']) {
      for (const bg of ['asphalt', 'panel']) {
        const a = token(fg);
        const b = token(bg);
        expect(a && b, `--${fg} e --${bg} definidos em hex`).toBeTruthy();
        expect(contrast(a!, b!), `--${fg} sobre --${bg}`).toBeGreaterThanOrEqual(4.5);
      }
    }
  });

  it('texto dos botões tem AA', () => {
    expect(contrast(token('asphalt')!, token('sign')!), 'escuro sobre amarelo').toBeGreaterThanOrEqual(4.5);
    expect(contrast(token('text')!, token('panel-2')!), 'claro sobre --panel-2').toBeGreaterThanOrEqual(4.5);
    expect(contrast(token('asphalt')!, token('kick')!), 'escuro sobre ciano').toBeGreaterThanOrEqual(4.5);
  });

  it('define os tokens do tema', () => {
    for (const name of ['neon-a', 'neon-b', 'chamfer']) expect(root).toContain(`--${name}:`);
  });
});
