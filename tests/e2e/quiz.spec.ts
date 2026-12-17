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

const comNivel = async (page: Page, level: string) => {
  await page.addInitScript((lvl) => {
    if (localStorage.getItem('hitconfirm:jogo') === null) {
      localStorage.setItem('hitconfirm:jogo', 'sf6');
      localStorage.setItem('sf6guia:progress', JSON.stringify({ learned: [], notation: 'arrows', level: lvl }));
    }
  }, level);
  await page.goto('/');
};

test('refazer e pular mantém o nível', async ({ page }) => {
  await comNivel(page, 'avancado');
  await page.getByRole('button', { name: 'Refazer quiz' }).click();
  await expect(page.getByText('Pergunta 1 de 3')).toBeVisible();
  await page.getByRole('button', { name: 'Pular' }).click();
  await expect(page.getByRole('heading', { name: 'Para o seu nível' })).toBeVisible();
  expect(await nivelSalvo(page)).toBe('avancado');
  await expect(page.getByText('Seu nível: Avançado')).toBeVisible();
});

test('menu mostra o nível e troca de jogo', async ({ page }) => {
  await comNivel(page, 'intermediario');
  await expect(page.getByText('Seu nível: Intermediário')).toBeVisible();
  await page.getByRole('button', { name: 'Trocar jogo' }).click();
  await expect(page.getByRole('heading', { name: 'Escolha seu jogo' })).toBeVisible();
  await page.getByRole('list', { name: 'Jogos' }).getByRole('button', { name: /Street Fighter 6/ }).click();
  await expect(page.getByRole('heading', { name: 'Treine o que importa.' })).toBeVisible();
});

test('sem nível, o menu chama para o quiz', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('hitconfirm:jogo', 'sf6'));
  await page.goto('/');
  await expect(page.getByText(/Seu nível:/)).toHaveCount(0);
  await page.getByRole('button', { name: 'Fazer o quiz' }).click();
  await expect(page.getByText('Pergunta 1 de 3')).toBeVisible();
});
