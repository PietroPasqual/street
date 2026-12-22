import { expect, test, type Page } from './fixtures';

const combos = async (page: Page) => {
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Combos', exact: true }).click();
  await page.locator('.combo').first().waitFor();
};
const avisos = (page: Page) => page.locator('.toast');

test('copiar avisa com o comando copiado, e o aviso some sozinho', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await combos(page);
  await page.locator('.combo').first().getByRole('button', { name: 'Copiar' }).click();
  await expect(avisos(page)).toHaveCount(1);
  await expect(avisos(page)).toContainText('Combo copiado');
  const copiado = await page.evaluate(() => navigator.clipboard.readText());
  await expect(avisos(page).locator('.toast__detail')).toHaveText(copiado);
  await expect(avisos(page)).toHaveCount(0, { timeout: 6000 });
});

test('sem acesso à área de transferência, o aviso diz o que fazer', async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'clipboard', { value: { writeText: () => Promise.reject(new Error('negado')) } });
  });
  await combos(page);
  await page.locator('.combo').first().getByRole('button', { name: 'Copiar' }).click();
  await expect(avisos(page)).toHaveClass(/toast--failed/);
  await expect(avisos(page)).toContainText('use Ctrl+C');
});

test('os avisos empilham com o mais novo na frente e no máximo três', async ({ page }) => {
  await combos(page);
  for (let i = 0; i < 4; i++) {
    await page.locator('.combo').nth(i).getByRole('button', { name: /Marcar como aprendido|Aprendido/ }).click();
  }
  await expect(avisos(page)).toHaveCount(3);
  await expect(avisos(page).last()).toContainText('4 de');
  const ordem = await avisos(page).evaluateAll((els) => els.map((el) => Number(getComputedStyle(el).zIndex)));
  expect(ordem).toEqual([1, 2, 3]);
  // com o ponteiro em cima, a pilha abre e todos ficam legíveis
  await avisos(page).last().hover();
  await expect.poll(() => avisos(page).evaluateAll((els) => {
    const r = els.map((el) => el.getBoundingClientRect());
    return r.slice(1).every((b, i) => r[i].bottom <= b.top + 1);
  })).toBe(true);
});

test('a 360 px o aviso cabe na tela', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 640 });
  await combos(page);
  await page.locator('.combo').first().getByRole('button', { name: 'Marcar como aprendido' }).click();
  const caixa = (await avisos(page).boundingBox())!;
  expect(caixa.x).toBeGreaterThanOrEqual(0);
  expect(caixa.x + caixa.width).toBeLessThanOrEqual(360);
});
