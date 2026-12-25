import { expect, test, type Page } from './fixtures-gbvsr';
import { test as limpo } from '@playwright/test';
import { tocar, toque } from './teclas';

const nav = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name, exact: true }).click();
const estado = (page: Page) => page.locator('.board__status');

limpo('escolher o Granblue leva ao quiz e ao início do Granblue', async ({ page }) => {
  await page.goto('/');
  const cartao = page.getByRole('list', { name: 'Jogos' }).getByRole('button', { name: /Granblue Fantasy Versus: Rising/ });
  await expect(cartao).toContainText('43 lutadores, combos e treino');
  await cartao.click();
  await page.getByRole('button', { name: 'Pular' }).click();
  await expect(page.locator('.brand__tag')).toHaveText('para Granblue Fantasy Versus: Rising');
  await expect(page.locator('.sidebar__foot')).toContainText('Dustloop');
  await expect(page.locator('html')).toHaveAttribute('data-game', 'gbvsr');
  expect(await page.evaluate(() => localStorage.getItem('hitconfirm:jogo'))).toBe('gbvsr');
});

test('o elenco e a página do lutador são do Granblue', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Personagens');
  await expect(page.getByRole('button', { name: /^Ryu/ })).toHaveCount(0);
  await page.getByRole('button', { name: /^Percival/ }).click();
  await expect(page.getByRole('heading', { name: 'Percival', level: 1 })).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Skybound Arts' })).toBeVisible();
  await expect(page.locator('img.detail__portrait')).toHaveAttribute('src', /art\/gbvsr\/portraits\/percival\.webp/);
  await expect(page.locator('.cap--heavy').first()).toHaveText('H');
  await expect(page.locator('.cap--dust').first()).toHaveText('U');
});

test('os combos filtram pelas duas barras do Granblue', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Combos');
  const recurso = page.getByRole('combobox', { name: /Recurso/ });
  for (const nome of ['Skybound', 'Bravura']) await expect(recurso.locator('option', { hasText: nome })).toHaveCount(1);
  await expect(recurso.locator('option', { hasText: 'Tensão' })).toHaveCount(0);
  // só existe um jeito de jogar: não há o que escolher entre Clássico e outro controle
  await expect(page.getByRole('button', { name: 'Clássico' })).toHaveCount(0);
});

test('o progresso do Granblue fica separado', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Combos');
  await page.getByRole('button', { name: 'Marcar como aprendido' }).first().click();
  const salvo = await page.evaluate(() => ({
    granblue: JSON.parse(localStorage.getItem('hitconfirm:progress:gbvsr') ?? '{}').learned?.length,
    sf6: localStorage.getItem('sf6guia:progress'),
  }));
  expect(salvo).toEqual({ granblue: 1, sf6: null });
});

test('o treino aceita o comando técnico e o simples', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Treino');
  await expect(page.getByTestId('live').locator('[data-button]')).toHaveText(['L', 'M', 'H', 'U', 'S', 'T']);
  await page.getByRole('button', { name: 'Movimentos' }).click();
  // W/A/S/D; U I K J P O = L M H U Skill Agarrão
  await tocar(page, [
    [0, 's', true],
    [40, 'd', true],
    [80, 's', false],
    ...toque(110, 'k'),
    [160, 'd', false],
  ]);
  await expect(estado(page)).toHaveText('Acertou!');
  await page.getByLabel('Movimento').selectOption({ label: 'Skybound Art (236236H)' });
  await tocar(page, [
    [0, 'p', true],
    [4, 'o', true],
    [60, 'p', false],
    [62, 'o', false],
  ]);
  await expect(estado(page)).toHaveText('Acertou!');
});

test('no Triple Attack qualquer ataque serve no segundo e no terceiro golpe', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Treino');
  await page.getByRole('button', { name: 'Movimentos' }).click();
  await page.getByLabel('Movimento').selectOption({ label: 'Triple Attack (c.HHH)' });
  await tocar(page, [...toque(0, 'k'), ...toque(220, 'u'), ...toque(440, 'i')]);
  await expect(estado(page)).toHaveText('Acertou!');
  await expect(page.locator('.steps .step[data-status="ok"]')).toHaveCount(3);
});

test('o Raging Strike pede M e H juntos e tem atalho na calibração', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Treino');
  await page.getByRole('button', { name: 'Movimentos' }).click();
  await page.getByLabel('Movimento').selectOption({ label: 'Raging Strike e Raging Chain (RS~RC)' });
  await tocar(page, [...toque(0, 'i'), ...toque(3, 'k'), ...toque(300, 'i'), ...toque(303, 'k')]);
  await expect(estado(page)).toHaveText('Acertou!');
  await page.getByText('Calibrar teclas e botões').click();
  await expect(page.getByRole('row', { name: /Raging Strike \(M\+H\)/ })).toContainText('Nada');
});

test('no modo Botões os golpes viram os botões de fábrica do controle', async ({ page }) => {
  await page.addInitScript(() =>
    localStorage.setItem('hitconfirm:progress:gbvsr', '{"learned":[],"notation":"buttons","device":"xbox","level":"iniciante"}'),
  );
  await page.goto('/');
  await nav(page, 'Personagens');
  await page.locator('[data-anchor="gran"] .tile').click();
  // H é o B do Xbox
  await expect(page.locator('.combo .cap--heavy').first()).toHaveText('B');
});

test('controles e novidades são do Granblue', async ({ page }) => {
  await page.goto('/');
  const lista = page.getByRole('list', { name: 'Próximas atualizações do Granblue Fantasy Versus: Rising' });
  await expect(lista.getByText('Versão 2.61', { exact: true })).toBeVisible();
  await nav(page, 'Controles');
  await expect(page.getByRole('heading', { name: 'Clássico ou Moderno?' })).toHaveCount(0);
  await page.getByRole('tab', { name: 'Controle e Arcade Stick' }).click();
  await expect(page.locator('.keymap').first().getByText('LT / L2', { exact: true })).toBeVisible();
});
