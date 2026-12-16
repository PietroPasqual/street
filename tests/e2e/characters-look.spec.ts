import { expect, test, type Page } from '@playwright/test';

const nav = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name, exact: true }).click();
const roster = (page: Page) => page.getByRole('list', { name: 'Elenco' });

test.beforeEach(async ({ page }) => {
  await page.goto('/');
  await page.evaluate(() => localStorage.clear());
  await page.goto('/');
});

test('card mostra progresso de combos', async ({ page }) => {
  await nav(page, 'Combos');
  await page.getByLabel('Personagem').selectOption({ label: 'Ryu' });
  await page.getByRole('button', { name: 'Marcar como aprendido' }).first().click();
  await nav(page, 'Personagens');
  await expect(roster(page).getByRole('button', { name: /^Ryu/ })).toContainText(/1\/\d+ combos/);
});

test('lutador sem combos não mostra progresso', async ({ page }) => {
  await nav(page, 'Personagens');
  const lily = roster(page).getByRole('button', { name: /^Lily/ });
  await expect(lily).toBeVisible();
  await expect(lily).not.toContainText('combos');
  await expect(lily).not.toContainText('0/0');
});

test('banner do lutador não estoura a janela estreita', async ({ page }) => {
  await page.setViewportSize({ width: 820, height: 700 });
  await nav(page, 'Personagens');
  await roster(page).getByRole('button', { name: /^Ryu/ }).click();
  const banner = page.locator('.detail__banner');
  await expect(banner).toBeVisible();
  await expect(banner.getByRole('heading', { name: 'Ryu', level: 1 })).toBeVisible();
  const overflow = await page.locator('main').evaluate((m) => m.scrollWidth - m.clientWidth);
  expect(overflow).toBeLessThanOrEqual(0);
});
