// Sem o fixture: o quiz aparece depois de escolher o jogo pela primeira vez.
import { expect, test, type Page } from '@playwright/test';

const abrirQuiz = async (page: Page) => {
  await page.goto('/');
  await page.getByRole('list', { name: 'Jogos' }).getByRole('button', { name: /Street Fighter 6/ }).click();
  await expect(page.getByText('Pergunta 1 de 3')).toBeVisible();
};
const nivelSalvo = (page: Page) =>
  page.evaluate(() => JSON.parse(localStorage.getItem('sf6guia:progress') ?? '{}').level);

test('responde e vê o nível', async ({ page }) => {
  await abrirQuiz(page);
  await expect(page.getByRole('heading', { name: 'Há quanto tempo você joga jogos de luta?' })).toBeVisible();
  await page.getByRole('button', { name: 'Alguns meses' }).click();
  await expect(page.getByText('Pergunta 2 de 3')).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Você já faz combos de 3 golpes ou mais?' })).toBeVisible();
  await page.getByRole('button', { name: 'No treino' }).click();
  await expect(page.getByText('Pergunta 3 de 3')).toBeVisible();
  await page.getByRole('button', { name: 'Às vezes' }).click();
  await expect(page.getByRole('heading', { name: 'Seu nível: Intermediário' })).toBeVisible();
  expect(await nivelSalvo(page)).toBeUndefined();
  await page.getByRole('button', { name: 'Começar' }).click();
  await expect(page.getByRole('heading', { name: 'Treine o que importa.' })).toBeVisible();
  expect(await nivelSalvo(page)).toBe('intermediario');
});

test('pular na primeira pergunta não grava nível', async ({ page }) => {
  await abrirQuiz(page);
  await page.getByRole('button', { name: 'Pular' }).click();
  await expect(page.getByRole('heading', { name: 'Bons para começar' })).toBeVisible();
  expect(await nivelSalvo(page)).toBeUndefined();
});

test('atalhos não saem do quiz', async ({ page }) => {
  await abrirQuiz(page);
  await page.keyboard.press('2');
  await expect(page.getByRole('heading', { name: 'Há quanto tempo você joga jogos de luta?' })).toBeVisible();
  await expect(page.getByRole('navigation')).toHaveCount(0);
});
