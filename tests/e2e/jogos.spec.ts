// Sem o fixture: aqui o jogo ainda não foi escolhido.
import { expect, test, type Page } from '@playwright/test';

const escolha = (page: Page) => page.getByRole('heading', { name: 'Escolha seu jogo' });
const jogos = (page: Page) => page.getByRole('list', { name: 'Jogos' });

test('primeira abertura mostra a escolha de jogo sem menu', async ({ page }) => {
  await page.goto('/');
  await expect(escolha(page)).toBeVisible();
  await expect(page.getByRole('navigation')).toHaveCount(0);
  const botoes = jogos(page).getByRole('button');
  await expect(botoes).toHaveCount(1);
  await expect(botoes.first()).toHaveAccessibleName(/Street Fighter 6/);
});

test('em breve não é clicável', async ({ page }) => {
  await page.goto('/');
  await expect(jogos(page).getByText('Tekken 8')).toBeVisible();
  await expect(jogos(page).getByText('Guilty Gear -Strive-')).toBeVisible();
  await expect(jogos(page).getByText('Em breve')).toHaveCount(2);
  await expect(page.getByRole('button', { name: /Tekken|Guilty/ })).toHaveCount(0);
  await jogos(page).getByText('Tekken 8').click();
  await expect(escolha(page)).toBeVisible();
  expect(await page.evaluate(() => localStorage.getItem('hitconfirm:jogo'))).toBeNull();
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

test('jogo em breve salvo volta para a escolha', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('hitconfirm:jogo', 'tekken8'));
  await page.goto('/');
  await expect(escolha(page)).toBeVisible();
});

test('cartão em breve não reage ao mouse', async ({ page }) => {
  await page.goto('/');
  const art = page.locator('.game--soon .game__art').first();
  const antes = await art.evaluate((el) => getComputedStyle(el).filter);
  await art.hover();
  await page.waitForTimeout(250);
  expect(await art.evaluate((el) => getComputedStyle(el).filter)).toBe(antes);
});
