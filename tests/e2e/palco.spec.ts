import { expect, test, type Page } from '@playwright/test';

const JOGOS = {
  sf6: { chave: 'sf6guia:progress', id: 'chun-li', nome: 'Chun-Li', pilula: /^SF6Clássico\d+ combos$/ },
  tekken8: { chave: 'hitconfirm:progress:tekken8', id: 'armor-king', nome: 'Armor King', pilula: /^Tekken 8\d+ combos$/ },
  ggst: { chave: 'hitconfirm:progress:ggst', id: 'ramlethal', nome: 'Ramlethal Valentine', pilula: /^GGSTClássico\d+ combos$/ },
  gbvsr: { chave: 'hitconfirm:progress:gbvsr', id: 'avatar-belial', nome: 'Avatar Belial', pilula: /^GBVSR\d+ combos$/ },
  '2xko': { chave: 'hitconfirm:progress:2xko', id: 'blitzcrank', nome: 'Blitzcrank', pilula: /^2XKO\d+ combos$/ },
  bbcf: { chave: 'hitconfirm:progress:bbcf', id: 'valkenhayn', nome: 'Valkenhayn', pilula: /^BBCF\d+ combos$/ },
} as const;
type Jogo = keyof typeof JOGOS;

async function abrir(page: Page, jogo: Jogo) {
  const { chave, id } = JOGOS[jogo];
  await page.addInitScript(
    ({ jogo, chave }) => {
      localStorage.setItem('hitconfirm:jogo', jogo);
      if (localStorage.getItem(chave) === null)
        localStorage.setItem(chave, '{"learned":[],"notation":"arrows","level":"iniciante"}');
    },
    { jogo, chave },
  );
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Personagens', exact: true }).click();
  await page.locator(`[data-anchor="${id}"] .tile`).click();
}

for (const jogo of Object.keys(JOGOS) as Jogo[]) {
  test(`o palco de ${jogo} diz o jogo, o controle, os combos e o domínio`, async ({ page }) => {
    await abrir(page, jogo);
    const { nome, pilula } = JOGOS[jogo];
    const palco = page.locator('.detail__banner');
    await expect(palco.getByRole('heading', { name: nome, level: 1 })).toBeVisible();
    await expect(palco.locator('.stage__pill')).toHaveText(pilula);
    await expect(palco.locator('.stage__mark')).toHaveText(nome);
    expect(await palco.locator('.stage__mark').evaluate((el) => getComputedStyle(el).color)).toBe('rgba(255, 255, 255, 0.05)');

    const dominio = palco.getByRole('progressbar', { name: `Domínio de ${nome}` });
    const total = Number(await dominio.getAttribute('aria-valuemax'));
    await expect(palco.locator('.mastery__seg')).toHaveCount(total);
    await expect(palco.locator('.mastery__count')).toHaveText(`0/${total}`);
    await page.getByRole('button', { name: 'Marcar como aprendido' }).first().click();
    await expect(palco.locator('.mastery__count')).toHaveText(`1/${total}`);
    await expect(dominio).toHaveAttribute('aria-valuenow', '1');
    await expect(palco.locator('.mastery__seg--on')).toHaveCount(1);
  });
}

test('os controles do palco mudam os combos da página e o menu acompanha', async ({ page }) => {
  await abrir(page, 'sf6');
  const palco = page.locator('.detail__banner');
  const menu = page.getByRole('complementary');
  await palco.getByRole('button', { name: 'Números' }).click();
  await expect(menu.getByRole('button', { name: 'Números' })).toHaveAttribute('aria-pressed', 'true');
  await palco.getByRole('button', { name: 'Moderno' }).click();
  await expect(menu.getByRole('button', { name: 'Moderno' })).toHaveAttribute('aria-pressed', 'true');
  await expect(palco.locator('.stage__pill')).toContainText('Moderno');
});

test('o Tekken não tem controle simplificado, então o palco não oferece a troca', async ({ page }) => {
  await abrir(page, 'tekken8');
  await expect(page.locator('.detail__banner').getByRole('group', { name: 'Escrita dos golpes' })).toBeVisible();
  await expect(page.locator('.detail__banner').getByRole('group', { name: 'Controle dos combos' })).toHaveCount(0);
});

// a janela mínima do app, nas escalas do Windows, e a janela cheia de um notebook 1366x768 a 150%
for (const [largura, altura, escala] of [[720, 560, 1], [720, 560, 1.25], [720, 560, 1.5], [911, 512, 1.5], [360, 740, 2]] as const) {
  test.describe(`${largura}x${altura} a ${escala * 100}%`, () => {
    test.use({ viewport: { width: largura, height: altura }, deviceScaleFactor: escala });
    for (const jogo of Object.keys(JOGOS) as Jogo[]) {
      test(`nada do palco de ${jogo} fica cortado`, async ({ page }) => {
        await abrir(page, jogo);
        const palco = page.locator('.detail__banner');
        await expect(palco).toBeVisible();
        const fora = await palco.evaluate((el) => {
          const box = el.getBoundingClientRect();
          return [...el.querySelectorAll('.stage__copy *')]
            .filter((n) => n.getClientRects().length > 0)
            .filter((n) => {
              const r = n.getBoundingClientRect();
              return r.left < box.left - 1 || r.right > box.right + 1 || r.top < box.top - 1 || r.bottom > box.bottom + 1;
            })
            .map((n) => `${n.className || n.tagName}: ${n.textContent?.slice(0, 30)}`);
        });
        expect(fora).toEqual([]);
        expect(await page.locator('main').evaluate((m) => m.scrollWidth <= m.clientWidth)).toBe(true);
      });
    }
  });
}
