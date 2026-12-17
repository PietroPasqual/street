import { expect, test } from './fixtures';

test('a página do Ryu divide a escada em degraus com o progresso de cada um', async ({ page }) => {
  await page.goto('/');
  await page.evaluate(() => localStorage.clear());
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Personagens', exact: true }).click();
  await page.getByRole('button', { name: /^Ryu/ }).click();

  const degraus = page.locator('.rung');
  await expect(degraus).toHaveCount(3);
  await expect(degraus.nth(0).locator('.rung__title')).toHaveText(/Degrau 1\s*Fácil/);
  await expect(degraus.nth(1).locator('.rung__title')).toHaveText(/Degrau 2\s*Média/);
  await expect(degraus.nth(2).locator('.rung__title')).toHaveText(/Degrau 3\s*Difícil/);
  await expect(degraus.nth(0).locator('.rung__count')).toHaveText('0/4');
  await expect(degraus.nth(1).locator('.combo')).toHaveCount(4);

  const facil = page.getByRole('region', { name: /Degrau 1/ });
  await facil.getByRole('button', { name: 'Marcar como aprendido' }).first().click();
  await expect(facil.locator('.rung__count')).toHaveText('1/4');
  await expect(facil.getByRole('progressbar')).toHaveAttribute('aria-valuenow', '1');

  // o degrau 2 completo fica verde
  const medio = page.getByRole('region', { name: /Degrau 2/ });
  const marcar = medio.getByRole('button', { name: 'Marcar como aprendido' });
  for (let resta = 3; resta >= 0; resta--) {
    await marcar.first().click();
    await expect(marcar).toHaveCount(resta);
  }
  await expect(medio).toHaveClass(/rung--done/);
  await expect(medio.locator('.rung__count')).toHaveText('4/4');
});
