import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const pkg = JSON.parse(readFileSync(new URL('../package.json', import.meta.url), 'utf8')) as { build: Record<string, unknown> };

describe('instalador', () => {
  it('usa compressão máxima', () => {
    expect(pkg.build.compression).toBe('maximum');
  });
  it('leva só os idiomas do navegador embutido que o app usa', () => {
    expect(pkg.build.electronLanguages).toEqual(['pt-BR', 'en-US']);
  });
});
