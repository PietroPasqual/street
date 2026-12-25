import { expect, test, type Page } from './fixtures-bbcf';
import { test as limpo } from '@playwright/test';
import { tocar, toque } from './teclas';

const nav = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name, exact: true }).click();
const estado = (page: Page) => page.locator('.board__status');

/** Abre o Treino num movimento da lista. W/A/S/D; J K L U = A B C D */
async function movimento(page: Page, label: string) {
  await page.goto('/');
  await nav(page, 'Treino');
  await page.getByRole('button', { name: 'Movimentos' }).click();
  await page.getByLabel('Movimento').selectOption({ label });
}

limpo('escolher o BlazBlue leva ao quiz e ao início do BlazBlue', async ({ page }) => {
  await page.goto('/');
  const cartao = page.getByRole('list', { name: 'Jogos' }).getByRole('button', { name: /BlazBlue/ });
  await expect(cartao).toContainText('36 lutadores, combos e treino');
  await cartao.click();
  await page.getByRole('button', { name: 'Pular' }).click();
  await expect(page.locator('.brand__tag')).toHaveText('para BlazBlue: Central Fiction');
  await expect(page.locator('.sidebar__foot')).toContainText('Dustloop');
  await expect(page.locator('html')).toHaveAttribute('data-game', 'bbcf');
  expect(await page.evaluate(() => localStorage.getItem('hitconfirm:jogo'))).toBe('bbcf');
});

test('o elenco e a página do lutador são do BlazBlue e dizem a data da wiki', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Personagens');
  await expect(page.getByRole('button', { name: /^Ryu/ })).toHaveCount(0);
  await page.locator('[data-anchor="ragna"] .tile').click();
  await expect(page.getByRole('heading', { name: 'Ragna', level: 1 })).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Distortion Drives' })).toBeVisible();
  await expect(page.locator('main')).toContainText('Dustloop, página de ');
  await expect(page.locator('img.detail__portrait')).toHaveAttribute('src', /art\/bbcf\/portraits\/ragna\.webp/);
});

test('cada botão do BlazBlue tem a própria cor', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Treino');
  const botoes = page.getByTestId('live').locator('[data-button]');
  await expect(botoes).toHaveText(['A', 'B', 'C', 'D']);
  const cores = await botoes.evaluateAll((bs) => bs.map((b) => getComputedStyle(b).getPropertyValue('--c')));
  expect(new Set(cores).size).toBe(4);
});

test('os combos filtram por Heat e por Overdrive', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Combos');
  const recurso = page.getByRole('combobox', { name: /Recurso/ });
  for (const nome of ['Heat', 'Overdrive']) await expect(recurso.locator('option', { hasText: nome })).toHaveCount(1);
  await expect(recurso.locator('option', { hasText: 'Tensão' })).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Clássico' })).toHaveCount(0);
});

test('o progresso do BlazBlue fica separado', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Combos');
  await page.getByRole('button', { name: 'Marcar como aprendido' }).first().click();
  const salvo = await page.evaluate(() => ({
    bbcf: JSON.parse(localStorage.getItem('hitconfirm:progress:bbcf') ?? '{}').learned?.length,
    ggst: localStorage.getItem('hitconfirm:progress:ggst'),
    sf6: localStorage.getItem('sf6guia:progress'),
  }));
  expect(salvo).toEqual({ bbcf: 1, ggst: null, sf6: null });
});

test('o Rapid Cancel é A, B e C juntos', async ({ page }) => {
  await movimento(page, 'Rapid Cancel (5C > RC)');
  await tocar(page, [...toque(0, 'l'), ...toque(220, 'j'), ...toque(222, 'k'), ...toque(224, 'l')]);
  await expect(estado(page)).toHaveText('Acertou!');
});

test('o Overdrive aceita os quatro botões entrando um por um', async ({ page }) => {
  await movimento(page, 'Overdrive (OD)');
  await tocar(page, [
    [0, 'j', true],
    [60, 'k', true],
    [120, 'l', true],
    [180, 'u', true],
    [400, 'j', false],
    [402, 'k', false],
    [404, 'l', false],
    [406, 'u', false],
  ]);
  await expect(estado(page)).toHaveText('Acertou!');
});

test('no modo Botões os golpes viram os botões de fábrica do controle', async ({ page }) => {
  await page.addInitScript(() =>
    localStorage.setItem('hitconfirm:progress:bbcf', '{"learned":[],"notation":"buttons","device":"xbox","level":"iniciante"}'),
  );
  await page.goto('/');
  await nav(page, 'Personagens');
  await page.locator('[data-anchor="ragna"] .tile').click();
  // o básico começa por 2A, 5B e 5C: X, Y e B do Xbox
  const teclas = page.locator('.combo').first().locator('.cap--btn');
  for (const [i, botao] of ['X', 'Y', 'B'].entries()) await expect(teclas.nth(i)).toHaveText(botao);
});

test('o início avisa da próxima lutadora e o guia diz que as teclas são sugestão', async ({ page }) => {
  await page.goto('/');
  const lista = page.getByRole('list', { name: /Próximas atualizações do BlazBlue/ });
  await expect(lista.getByText('Trinity Glassfille', { exact: true })).toBeVisible();
  await nav(page, 'Controles');
  await expect(page.getByRole('heading', { name: 'Clássico ou Moderno?' })).toHaveCount(0);
  await expect(page.getByText('Teclas sugeridas pelo app')).toBeVisible();
  await page.getByRole('tab', { name: 'Controle e Arcade Stick' }).click();
  await expect(page.locator('.keymap').first().getByText('X / □', { exact: true })).toBeVisible();
});
