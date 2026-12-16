import { expect, test, type Page } from '@playwright/test';

const nav = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name, exact: true }).click();

test.beforeEach(async ({ page }) => {
  await page.goto('/');
  await page.evaluate(() => localStorage.clear());
  await page.goto('/');
});

test('mostra o progresso de combos', async ({ page }) => {
  await nav(page, 'Combos');
  await page.getByRole('button', { name: 'Marcar como aprendido' }).first().click();
  await nav(page, 'Início');
  await expect(page.getByText(/^1 de \d+ combos aprendidos$/)).toBeVisible();
  const bar = page.getByRole('progressbar', { name: 'Combos aprendidos' });
  await expect(bar).toHaveAttribute('aria-valuenow', '1');
});

test('continua do último personagem', async ({ page }) => {
  await nav(page, 'Personagens');
  await page.getByRole('button', { name: /^Ryu/ }).click();
  await nav(page, 'Início');
  await page.getByRole('button', { name: 'Continuar com Ryu' }).click();
  await expect(page.getByRole('heading', { name: 'Ryu', level: 1 })).toBeVisible();
  await page.reload();
  await expect(page.getByRole('button', { name: 'Continuar com Ryu' })).toBeVisible();
});

test('sem histórico não há botão de continuar, e os atalhos continuam', async ({ page }) => {
  await expect(page.getByRole('button', { name: /^Continuar com/ })).toHaveCount(0);
  for (const name of ['Configurar meu controle', 'Escolher personagem', 'Treinar combos']) {
    await expect(page.getByRole('button', { name })).toBeVisible();
  }
});
