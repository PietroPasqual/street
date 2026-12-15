import type { Dir } from './types';

/**
 * Direção em notação numpad (1–9) a partir das direções seguradas.
 * SOCD no padrão de torneio: esquerda+direita = neutro, cima+baixo = cima.
 * Do lado direito da tela, frente é a esquerda.
 */
export function numpad(held: ReadonlySet<Dir>, facingRight: boolean): number {
  const left = held.has('left');
  const right = held.has('right');
  const up = held.has('up');
  const down = held.has('down') && !up;
  const horizontal = left === right ? 0 : (right === facingRight ? 1 : -1);
  const vertical = up ? 1 : down ? -1 : 0;
  return 5 + horizontal + vertical * 3;
}
