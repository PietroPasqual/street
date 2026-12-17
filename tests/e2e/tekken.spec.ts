import { expect, test, type Page } from './fixtures-tekken';
import { test as limpo } from '@playwright/test';

const nav = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name, exact: true }).click();
const abrirJin = async (page: Page) => {
  await page.goto('/');
  await nav(page, 'Personagens');
  await page.getByRole('button', { name: /^Jin/ }).first().click();
  await expect(page.getByRole('heading', { name: 'Jin', level: 1 })).toBeVisible();
};

limpo('escolher o Tekken leva ao quiz e ao início do Tekken', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('list', { name: 'Jogos' }).getByRole('button', { name: /Tekken 8/ }).click();
  await expect(page.getByText('Pergunta 1 de 3')).toBeVisible();
  await page.getByRole('button', { name: 'Pular' }).click();
  await expect(page.locator('.brand__tag')).toHaveText('para Tekken 8');
  expect(await page.evaluate(() => localStorage.getItem('hitconfirm:jogo'))).toBe('tekken8');
});

test('o elenco tem os 43 lutadores do Tekken', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Personagens');
  await expect(page.getByRole('button', { name: /^Jin/ }).first()).toBeVisible();
  await expect(page.getByRole('button', { name: /^Sol Badguy/ })).toHaveCount(0);
  await expect(page.getByRole('button', { name: /^Armor King/ })).toBeVisible();
  await expect(page.getByRole('button', { name: /^Roger Jr\./ })).toBeVisible();
});

test('a página do Jin tem Heat Engagers, Rage Art e arte oficial', async ({ page }) => {
  await abrirJin(page);
  await expect(page.getByRole('heading', { name: 'Heat Engagers' })).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Rage Art e Heat Smash' })).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Golpes especiais' })).toHaveCount(0);
  await expect(page.locator('img.detail__portrait')).toHaveAttribute('src', /art\/tekken8\/portraits\/jin\.webp/);
});

test('comandos do Tekken mostram setas e os botões 1 a 4', async ({ page }) => {
  await abrirJin(page);
  await expect(page.locator('.cap--btn', { hasText: /^4$/ }).first()).toBeVisible();
  await expect(page.locator('.cap--kick').first()).toBeVisible();
  await expect(page.locator('.cap--hold').first()).toBeVisible();
  await expect(page.locator('.cap--hold').first()).toHaveAttribute('title', 'Segure');
});

test('a página do Jin sobe de Fácil a Difícil', async ({ page }) => {
  await abrirJin(page);
  const niveis = await page.locator('.combo .diff').allTextContents();
  expect(niveis.indexOf('Difícil')).toBeGreaterThan(niveis.lastIndexOf('Fácil'));
  expect(niveis.lastIndexOf('Fácil')).toBeGreaterThanOrEqual(0);
});

test('combos do Tekken filtram por Heat e Parede', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Combos');
  const recurso = page.getByRole('combobox', { name: /Recurso/ });
  await expect(recurso.locator('option', { hasText: 'Heat' })).toHaveCount(1);
  await expect(recurso.locator('option', { hasText: 'Tensão' })).toHaveCount(0);
  const situacao = page.getByLabel('Situação');
  await expect(situacao.locator('option', { hasText: 'Parede' })).toHaveCount(1);
  await expect(situacao.locator('option', { hasText: 'Anti-aéreo' })).toHaveCount(0);
});

test('treino do Tekken só mostra o combo', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Treino');
  await expect(page.getByText(/A leitura dos comandos do Tekken 8 chega na próxima versão/)).toBeVisible();
  await expect(page.locator('.input .cap--btn').first()).toBeVisible();
  await expect(page.getByRole('button', { name: /Calibrar/ })).toHaveCount(0);
});

test('controles do Tekken explicam a notação', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Controles');
  await expect(page.getByRole('heading', { name: 'Clássico ou Moderno?' })).toHaveCount(0);
  await expect(page.getByText('Hitbox (leverless)').first()).toBeVisible();
  await expect(page.getByText('T! (Tornado)')).toBeVisible();
});

test('início e controle do Tekken 8: novidades anunciadas e botões padrão', async ({ page }) => {
  await page.goto('/');
  const lista = page.getByRole('list', { name: 'Próximas atualizações do Tekken 8' });
  await expect(lista.getByText('Yujiro Hanma (Baki)')).toBeVisible();
  await page.getByRole('navigation').getByRole('button', { name: 'Controles', exact: true }).click();
  await page.getByRole('tab', { name: 'Controle e Arcade Stick' }).click();
  await expect(page.getByRole('heading', { name: 'Botões padrão do jogo' })).toBeVisible();
  await expect(page.getByText('RB / R1', { exact: true })).toBeVisible();
});
