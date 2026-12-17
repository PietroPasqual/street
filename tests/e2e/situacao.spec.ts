import { test, expect, type Page } from './fixtures';

const nav = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name, exact: true }).click();

const ryu = async (page: Page) => {
  await page.goto('/');
  await nav(page, 'Personagens');
  await page.getByRole('button', { name: /^Ryu/ }).click();
  await expect(page.getByRole('heading', { name: 'Ryu', level: 1 })).toBeVisible();
};

test('filtro por situação', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Combos');
  const situacao = page.getByLabel('Situação');
  await expect(situacao.locator('option')).toHaveText([
    'Qualquer',
    'Confirmação',
    'Punição',
    'Anti-aéreo',
    'Counter Hit',
    'Canto',
    'Pulando',
  ]);
  await situacao.selectOption({ label: 'Canto' });
  const combos = page.locator('.combo');
  expect(await combos.count()).toBeGreaterThan(0);
  for (const tag of await page.locator('.combo .combo__situation').allTextContents()) expect(tag).toBe('Canto');
  expect(await page.locator('.combo .combo__situation').count()).toBe(await combos.count());
});

test('card mostra quando usar', async ({ page }) => {
  await ryu(page);
  const combos = page.locator('.combo');
  expect(await combos.count()).toBeGreaterThan(0);
  for (const when of await page.locator('.combo .combo__when').allTextContents()) expect(when).toMatch(/^Quando usar: ./);
  expect(await page.locator('.combo .combo__when').count()).toBe(await combos.count());
});

test('filtro sem resultado avisa e limpa a situação', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Combos');
  await page.getByLabel('Personagem').selectOption({ label: 'Zangief' });
  await page.getByLabel('Situação').selectOption({ label: 'Anti-aéreo' });
  await expect(page.getByText('Nenhum combo encontrado')).toBeVisible();
  await page.getByRole('button', { name: 'Limpar filtros' }).click();
  await expect(page.getByLabel('Situação')).toHaveValue('');
});

test('lutador em ordem de dificuldade', async ({ page }) => {
  await ryu(page);
  const levels = await page
    .locator('.combo .diff')
    .evaluateAll((els) => els.map((e) => Number((e.className.match(/diff--(\d)/) ?? [])[1])));
  expect(levels.length).toBeGreaterThan(1);
  expect([...levels].sort((a, b) => a - b)).toEqual(levels);
});
