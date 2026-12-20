import { expect, test, type Page } from './fixtures';

const open = async (page: Page) => {
  await page.addInitScript(() => {
    const w = window as unknown as { __pads: unknown[] };
    w.__pads = [];
    navigator.getGamepads = () => w.__pads as Gamepad[];
  });
  await page.goto('/');
  await page.evaluate(() => localStorage.clear());
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByText('Calibrar teclas e botões').click();
};

const pad = (pressed: number[] = [], axes = [0, 0, 0, 0]) => ({
  id: 'Hitbox de teste', index: 0, connected: true, mapping: 'standard', timestamp: 0,
  buttons: Array.from({ length: 17 }, (_, i) => ({ pressed: pressed.includes(i), touched: false, value: pressed.includes(i) ? 1 : 0 })),
  axes,
});
const setPad = (page: Page, p: unknown) =>
  page.evaluate((p) => {
    (window as unknown as { __pads: unknown[] }).__pads = [p];
    window.dispatchEvent(new Event('gamepadconnected'));
  }, p);

test('o monitor mostra a tecla e o botão que chegam, e se veio do D-pad ou do analógico', async ({ page }) => {
  await open(page);
  const monitor = page.getByTestId('monitor');
  await expect(monitor).toContainText('nada ainda');
  // tecla sem uso no Treino também aparece
  await page.keyboard.press('q');
  await expect(monitor).toHaveText('Detectado: Teclado — Q');

  await setPad(page, pad());
  await setPad(page, pad([13]));
  await expect(monitor).toHaveText('Detectado: Hitbox de teste — botão 13 (D-pad ↓)');
  await setPad(page, pad([], [-0.98, 0, 0, 0]));
  await expect(monitor).toHaveText('Detectado: Hitbox de teste — eixo 0: -0.98 (analógico)');
});

test('usar uma tecla de outro controle avisa e dá para desfazer', async ({ page }) => {
  await open(page);
  await page.getByRole('button', { name: 'Trocar HP' }).click();
  await page.keyboard.press('s');
  await expect(page.getByTestId('binding-HP')).toContainText('S');
  const aviso = page.locator('.calibrate__notice');
  await expect(aviso).toContainText('S era de Baixo; agora é de HP. Baixo ficou sem tecla.');

  await aviso.getByRole('button', { name: 'Desfazer' }).click();
  await expect(aviso).toHaveCount(0);
  await expect(page.getByTestId('binding-HP')).not.toContainText('S');
  await expect(page.getByTestId('binding-down')).toContainText('S');
  // o desfazer também fica salvo
  await page.reload();
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByText('Calibrar teclas e botões').click();
  await expect(page.getByTestId('binding-down')).toContainText('S');
});

test('restaurar o padrão pode ser desfeito', async ({ page }) => {
  await open(page);
  await page.getByRole('button', { name: 'Trocar HP' }).click();
  await page.keyboard.press('z');
  await expect(page.locator('.calibrate__notice')).toHaveCount(0);
  await page.getByRole('button', { name: 'Restaurar o padrão' }).click();
  await expect(page.getByTestId('binding-HP')).not.toContainText('Z');
  await page.locator('.calibrate__notice').getByRole('button', { name: 'Desfazer' }).click();
  await expect(page.getByTestId('binding-HP')).toContainText('Z');
});
