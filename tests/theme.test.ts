import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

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

describe('tema', () => {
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

  it('define os tokens do tema', () => {
    for (const name of ['neon-a', 'neon-b', 'chamfer']) expect(root).toContain(`--${name}:`);
  });
});
