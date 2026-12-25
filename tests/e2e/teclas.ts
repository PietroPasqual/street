import type { Page } from '@playwright/test';

/** [quando, em ms desde o começo; tecla; `true` desce e `false` solta]. */
export type Toque = [number, string, boolean];

/** Toca as teclas no relógio da página: o juiz mede em frames, e a ida e volta do teste atrasaria os apertos. */
export const tocar = (page: Page, toques: Toque[]) =>
  page.evaluate(async (lista) => {
    const inicio = performance.now();
    let antes = -Infinity;
    for (const [quando, tecla, desce] of lista) {
      const falta = inicio + quando - performance.now();
      // até 5 ms depois do anterior é o mesmo aperto: sem espera, a página não desenha no meio e não os separa
      if (falta > 0 && quando - antes > 5) await new Promise((ok) => setTimeout(ok, falta));
      antes = quando;
      const tipo = desce ? 'keydown' : 'keyup';
      const code = tecla === ',' ? 'Comma' : `Key${tecla.toUpperCase()}`;
      document.body.dispatchEvent(new KeyboardEvent(tipo, { code, key: tecla, bubbles: true, cancelable: true }));
    }
    // em ordem de tempo: botões juntos descem todos antes de o primeiro subir
  }, [...toques].sort((a, b) => a[0] - b[0]));

/** Aperta e solta. */
export const toque = (quando: number, tecla: string): Toque[] => [
  [quando, tecla, true],
  [quando + 25, tecla, false],
];

/** O app acusa o erro antes de o 2MK acabar (38 frames), e um 2MK novo nesse meio-tempo não sairia no jogo. */
export const fimDoGolpe = (page: Page) => page.waitForTimeout(350);

/** 2MK > 236HP do Ryu. `certo: false` pula a diagonal; `espera` é o tempo entre os dois apertos. */
export const poke = (page: Page, { certo = true, frente = 'd', soco = 'o', espera = 160 } = {}) =>
  tocar(page, [
    [0, 's', true],
    ...toque(20, 'k'),
    ...((certo
      ? [[espera - 40, frente, true], [espera - 15, 's', false]]
      : [[espera - 40, 's', false], [espera - 15, frente, true]]) as Toque[]),
    ...toque(20 + espera, soco),
    [60 + espera, frente, false],
  ]);
