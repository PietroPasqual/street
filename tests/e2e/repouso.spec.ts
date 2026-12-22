import { expect, test, type Page } from './fixtures';

const treino = async (page: Page) => {
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await expect(page.locator('.step--beam').first()).toBeVisible();
};
const feixe = (page: Page) => page.locator('.step--beam').first().evaluate((el) => getComputedStyle(el, '::before').animationPlayState);

test('três segundos sem comando param o feixe, e o primeiro aperto o devolve', async ({ page }) => {
  await treino(page);
  expect(await feixe(page)).toBe('running');
  // um aperto no meio do caminho recomeça a contagem
  await page.waitForTimeout(1800);
  await page.keyboard.press('u');
  await page.waitForTimeout(1800);
  await expect(page.locator('html')).not.toHaveAttribute('data-idle');
  await expect(page.locator('html')).toHaveAttribute('data-idle', '', { timeout: 3000 });
  expect(await feixe(page)).toBe('paused');

  await page.keyboard.press('u');
  await expect(page.locator('html')).not.toHaveAttribute('data-idle');
  expect(await feixe(page)).toBe('running');
});

test('sair do Treino antes dos três segundos não deixa rastro nem erro', async ({ page }) => {
  const erros: string[] = [];
  page.on('pageerror', (e) => erros.push(String(e)));
  page.on('console', (m) => m.type() === 'error' && !m.text().startsWith('Failed to load resource') && erros.push(m.text()));
  await treino(page);
  await page.waitForTimeout(500);
  await page.getByRole('navigation').getByRole('button', { name: 'Combos', exact: true }).click();
  await page.waitForTimeout(3300);
  await expect(page.locator('html')).not.toHaveAttribute('data-idle');
  expect(erros).toEqual([]);
});
