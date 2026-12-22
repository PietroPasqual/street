import { expect, test, type Page } from './fixtures';

const treino = async (page: Page, lutador = 'Ryu') => {
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByLabel('Personagem').selectOption({ label: lutador });
};
const situacao = (page: Page) => page.getByLabel('Situação');
const combo = (page: Page) => page.getByRole('combobox', { name: 'Combo', exact: true });
const guia = (page: Page) => page.getByTestId('setup');

test('a situação escolhida limita os combos e as setas', async ({ page }) => {
  await treino(page);
  const todos = await combo(page).locator('option').count();
  await situacao(page).selectOption({ label: 'Canto' });
  const canto = await combo(page).locator('option').count();
  expect(canto).toBeGreaterThan(1);
  expect(canto).toBeLessThan(todos);
  await expect(page.getByRole('button', { name: 'Anterior' })).toBeDisabled();
  for (let i = 1; i < canto; i++) await page.getByRole('button', { name: 'Próximo', exact: false }).first().click();
  await expect(page.getByRole('button', { name: /^Próximo/ })).toBeDisabled();
  await expect(guia(page).locator('summary')).toContainText('Canto');
});

test('só oferece situação que o lutador tem, e volta a todas quando o próximo não tem', async ({ page }) => {
  await treino(page, 'Lily');
  await situacao(page).selectOption({ label: 'Anti-aéreo' });
  await page.getByLabel('Personagem').selectOption({ label: 'Zangief' });
  await expect(situacao(page).locator('option', { hasText: 'Anti-aéreo' })).toHaveCount(0);
  await expect(situacao(page)).toHaveValue('');
  expect(await combo(page).locator('option').count()).toBeGreaterThan(1);
});

test('o guia diz como deixar o jogo para cada situação e continua aberto ao trocar', async ({ page }) => {
  await treino(page);
  await guia(page).locator('summary').click();
  await situacao(page).selectOption({ label: 'Punição' });
  await expect(guia(page)).toContainText('grave o golpe que você quer punir');
  await situacao(page).selectOption({ label: 'Canto' });
  await expect(guia(page).getByText('Posição ao reiniciar').first()).toBeVisible();
  await situacao(page).selectOption({ label: 'Confirmação' });
  await expect(guia(page)).toContainText('Aleatória');
  await expect(guia(page)).toContainText('ele conta erro');
  for (const parte of ['Primeiro, a execução', 'Depois, a decisão'])
    await expect(guia(page).getByRole('region', { name: parte })).toBeVisible();
});

test('na luta e nos movimentos soltos o guia some', async ({ page }) => {
  await treino(page);
  await expect(guia(page)).toBeVisible();
  await page.getByRole('group', { name: 'Modo da leitura' }).getByRole('button', { name: 'Luta' }).click();
  await expect(guia(page)).toHaveCount(0);
  await page.getByRole('group', { name: 'Modo da leitura' }).getByRole('button', { name: 'Treino' }).click();
  await page.getByRole('button', { name: 'Movimentos' }).click();
  await expect(guia(page)).toHaveCount(0);
});
