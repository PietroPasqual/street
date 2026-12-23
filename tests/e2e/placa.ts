import type { Locator } from '@playwright/test';

/** Quanto sobra, em px, entre o texto de cada peça e as bordas inclinadas da placa atrás dele. Negativo: o texto sai da placa. */
export const folga = (pecas: Locator, pseudo: '::before' | '::after' = '::before') =>
  pecas.evaluateAll(
    (els, pseudo) =>
      els.map((el) => {
        const caixa = el.getBoundingClientRect();
        const placa = getComputedStyle(el, pseudo);
        const inclinacao = new DOMMatrix(placa.transform).c;
        const esquerda = caixa.left + el.clientLeft + parseFloat(placa.left);
        const topo = caixa.top + el.clientTop + parseFloat(placa.top);
        const meio = topo + parseFloat(placa.height) / 2;
        const borda = (x: number, y: number) => x + inclinacao * (y - meio);
        const direita = esquerda + parseFloat(placa.width);
        const trecho = document.createRange();
        trecho.selectNodeContents(el);
        const sobras = [...trecho.getClientRects()].flatMap((r) => {
          // a caixa da linha é mais alta que a letra
          const [alto, baixo] = [r.top + r.height * 0.2, r.bottom - r.height * 0.2];
          return [alto, baixo].flatMap((y) => [r.left - borda(esquerda, y), borda(direita, y) - r.right]);
        });
        return { texto: el.textContent ?? '', sobra: Math.round(Math.min(...sobras) * 10) / 10 };
      }),
    pseudo,
  );
