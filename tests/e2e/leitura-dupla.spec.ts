import { calls, desktop, emitir } from './casca';
import { expect, test, type Page } from './fixtures';

const NOME = 'Xbox 360 Controller (XInput STANDARD GAMEPAD)';
const linhas = (page: Page) => page.locator('.log__row');

// O navegador e a casca enxergam o mesmo controle, e a leitura do navegador chega atrasada.
test('o controle que a casca já lê não é contado de novo pelo navegador', async ({ page }) => {
  await desktop(page);
  await page.addInitScript((id) => {
    const botoes = (n: number) => Array.from({ length: 17 }, (_, i) => ({ pressed: i === n, touched: false, value: i === n ? 1 : 0 }));
    // parado com o botão apertado, como numa leitura que ficou para trás
    navigator.getGamepads = () =>
      [{ id, index: 0, connected: true, mapping: 'standard', timestamp: 0, buttons: botoes(0), axes: [0, 0, 0, 0] }] as unknown as Gamepad[];
  }, NOME);
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await expect.poll(async () => (await calls(page, 'pads_start')).length).toBe(1);

  const casca = async (apertado: boolean) => {
    const buttons = Array.from({ length: 17 }, (_, i) => i === 0 && apertado);
    await emitir(page, 'pads', { pads: [{ name: NOME, buttons, axes: [0, 0, 0, 0] }] });
    await page.waitForTimeout(60);
  };
  await casca(false);
  const antes = await linhas(page).count();
  await casca(true);
  await casca(false);
  await casca(true);
  await expect(linhas(page)).toHaveCount(antes + 2);
});

test('trocar de lado começa outra leitura', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.keyboard.press('u');
  await expect(linhas(page)).toHaveCount(1);
  await page.getByRole('button', { name: 'Estou do lado direito' }).click();
  await expect(linhas(page)).toHaveCount(0);
  await page.keyboard.press('u');
  await expect(linhas(page)).toHaveCount(1);
});
