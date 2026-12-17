import { expect, test, type Page } from './fixtures';

const open = async (page: Page) => {
  await page.goto('/');
  await page.evaluate(() => localStorage.clear());
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByLabel('Personagem').selectOption({ label: 'Ryu' });
  await page.getByRole('combobox', { name: 'Combo', exact: true }).selectOption({ label: 'Poke com Hadoken' });
};

const steps = (page: Page) => page.getByRole('list', { name: 'Passos do combo' }).getByRole('listitem');
const log = (page: Page) => page.getByRole('list', { name: 'Seus inputs' }).getByRole('listitem');

test('o passo da vez fica destacado e anda com o combo', async ({ page }) => {
  await open(page);
  await expect(steps(page).nth(0)).toHaveAttribute('aria-current', 'step');
  await expect(steps(page).nth(0)).toHaveClass(/step--current/);
  await expect(steps(page).nth(1)).not.toHaveAttribute('aria-current', 'step');

  const k = page.keyboard;
  await k.down('s');
  await k.press('k');
  await expect(steps(page).nth(1)).toHaveAttribute('aria-current', 'step');
  await expect(steps(page).nth(0)).not.toHaveClass(/step--current/);

  await page.waitForTimeout(80);
  await k.down('d');
  await k.up('s');
  await k.press('o');
  await k.up('d');
  await expect(page.getByRole('status')).toContainText('Acertou');
  // tentativa terminada: nenhum passo é "o da vez"
  await expect(page.locator('.step--current')).toHaveCount(0);
});

test('o histórico mostra o intervalo em frames e as direções antes do aperto', async ({ page }) => {
  await open(page);
  const k = page.keyboard;
  // 2MK, depois 6HP sem passar pela diagonal, voltando ao neutro no meio
  await k.down('s');
  await k.press('k');
  await page.waitForTimeout(120);
  await k.up('s');
  await k.down('d');
  await k.press('o');
  await k.up('d');

  const newest = log(page).first();
  await expect(newest.locator('.log__gap')).toHaveText(/^\+\d+ ms \(\d+f\)$/);
  // o rastro mostra o neutro que quebrou o meia-lua
  const trail = newest.getByTestId('trail');
  await expect(trail).toBeVisible();
  await expect(trail.locator('.cap--neutral')).toHaveCount(1);
  // o primeiro aperto saiu na mesma direção que estava segurada: sem rastro
  await expect(log(page).nth(1).getByTestId('trail')).toHaveCount(0);
});
