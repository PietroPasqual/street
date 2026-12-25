// Sem o fixture: aqui o jogo ainda não foi escolhido.
import { expect, test, type Page } from '@playwright/test';

const escolha = (page: Page) => page.getByRole('heading', { name: 'Escolha seu jogo' });
const jogos = (page: Page) => page.getByRole('list', { name: 'Jogos' });

test('primeira abertura mostra a escolha de jogo sem menu', async ({ page }) => {
  await page.goto('/');
  await expect(escolha(page)).toBeVisible();
  await expect(page.getByRole('navigation')).toHaveCount(0);
  const botoes = jogos(page).getByRole('button');
  await expect(botoes).toHaveCount(6);
  await expect(botoes.first()).toHaveAccessibleName(/Street Fighter 6/);
  await expect(botoes.nth(1)).toHaveAccessibleName(/Tekken 8/);
  await expect(botoes.nth(2)).toHaveAccessibleName(/Guilty Gear -Strive-/);
  await expect(botoes.nth(3)).toHaveAccessibleName(/Granblue Fantasy Versus: Rising/);
  await expect(botoes.nth(4)).toHaveAccessibleName(/2XKO/);
  await expect(botoes.nth(5)).toHaveAccessibleName(/BlazBlue: Central Fiction/);
  await expect(jogos(page).getByText('Em breve')).toHaveCount(0);
});

test('os seis jogos cabem numa linha, em duas de três ou em três de dois', async ({ page }) => {
  await page.goto('/');
  const cartoes = jogos(page).getByRole('button');
  for (const [width, linhas] of [[1920, [6]], [1280, [6]], [900, [3, 3]], [720, [3, 3]], [560, [2, 2, 2]]] as const) {
    await page.setViewportSize({ width, height: 800 });
    await expect(cartoes).toHaveCount(6);
    const topos = await cartoes.evaluateAll((bs) => bs.map((b) => Math.round(b.getBoundingClientRect().top)));
    expect([...new Set(topos)].map((t) => topos.filter((x) => x === t).length), `${width}px`).toEqual([...linhas]);
    // nenhum nome passa da borda do cartão
    const sobra = await page.locator('.game__name').evaluateAll((ns) => ns.filter((n) => n.getBoundingClientRect().right > n.parentElement!.getBoundingClientRect().right || n.scrollWidth > n.clientWidth).map((n) => n.textContent));
    expect(sobra, `${width}px`).toEqual([]);
    // e o hífen de "-Strive-" não se separa da palavra
    expect(await page.locator('.game__word').evaluateAll((ws) => ws.every((w) => w.getClientRects().length === 1)), `${width}px`).toBe(true);
  }
});

test('tekken 8 abre com 43 lutadores', async ({ page }) => {
  await page.goto('/');
  const tekken = jogos(page).getByRole('button', { name: /Tekken 8/ });
  await expect(tekken).toContainText('43 lutadores, combos e treino');
  await tekken.click();
  expect(await page.evaluate(() => localStorage.getItem('hitconfirm:jogo'))).toBe('tekken8');
});

test('atalhos não pulam a escolha', async ({ page }) => {
  await page.goto('/');
  await expect(escolha(page)).toBeVisible();
  await page.keyboard.press('1');
  await page.keyboard.press('4');
  await expect(escolha(page)).toBeVisible();
  await expect(page.getByRole('navigation')).toHaveCount(0);
});

test('quem já usava chega ao início com o progresso', async ({ page }) => {
  await page.addInitScript(() => {
    if (localStorage.getItem('sf6guia:progress') === null)
      localStorage.setItem('sf6guia:progress', '{"learned":["ryu-confirmacao-leve"],"notation":"arrows"}');
  });
  await page.goto('/');
  await jogos(page).getByRole('button', { name: /Street Fighter 6/ }).click();
  await expect(page.getByRole('heading', { name: 'Há quanto tempo você joga jogos de luta?' })).toBeVisible();
  expect(await page.evaluate(() => localStorage.getItem('hitconfirm:jogo'))).toBe('sf6');
  await page.getByRole('button', { name: 'Pular' }).click();
  await expect(page.getByRole('heading', { name: 'Treine o que importa.' })).toBeVisible();
  await expect(page.locator('.progress__count')).toHaveText(/^1 de \d+ combos aprendidos$/);
  await expect(page.getByRole('navigation')).toHaveCount(1);
});

test('jogo salvo abre direto no início', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('hitconfirm:jogo', 'sf6'));
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'Treine o que importa.' })).toBeVisible();
  await expect(escolha(page)).toHaveCount(0);
});

test('jogo desconhecido salvo volta para a escolha', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('hitconfirm:jogo', 'tekken7'));
  await page.goto('/');
  await expect(escolha(page)).toBeVisible();
});
