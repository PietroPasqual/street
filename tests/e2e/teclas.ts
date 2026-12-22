import type { Page } from '@playwright/test';

/** [quando, em ms desde o começo; tecla; `true` desce e `false` solta]. */
export type Toque = [number, string, boolean];

/** Toca as teclas no relógio da página: o juiz mede em frames, e a ida e volta do teste atrasaria os apertos. */
export const tocar = (page: Page, toques: Toque[]) =>
  page.evaluate(async (lista) => {
    const inicio = performance.now();
    for (const [quando, tecla, desce] of lista) {
      const falta = inicio + quando - performance.now();
      if (falta > 0) await new Promise((ok) => setTimeout(ok, falta));
      const tipo = desce ? 'keydown' : 'keyup';
      const code = `Key${tecla.toUpperCase()}`;
      document.body.dispatchEvent(new KeyboardEvent(tipo, { code, key: tecla, bubbles: true, cancelable: true }));
    }
  }, toques);

/** Aperta e solta. */
export const toque = (quando: number, tecla: string): Toque[] => [
  [quando, tecla, true],
  [quando + 25, tecla, false],
];
