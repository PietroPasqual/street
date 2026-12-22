import { expect, test, type Page } from './fixtures';
import { tocar, toque } from './teclas';

const open = async (page: Page, combo = 'Poke com Hadoken') => {
  await page.goto('/');
  await page.evaluate(() => localStorage.clear());
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByLabel('Personagem').selectOption({ label: 'Ryu' });
  await page.getByRole('combobox', { name: 'Combo', exact: true }).selectOption({ label: combo });
};
const steps = (page: Page) => page.getByRole('list', { name: 'Passos do combo' }).getByRole('listitem');
const live = (page: Page) => page.getByTestId('live');

test('o painel acende o que está apertado e apaga ao soltar, até na pausa', async ({ page }) => {
  await open(page);
  const k = page.keyboard;
  await expect(live(page)).toHaveAttribute('data-dir', '5');
  await k.down('s');
  await k.down('d');
  await k.down('o');
  await expect(live(page)).toHaveAttribute('data-dir', '3');
  await expect(live(page).locator('[data-button=HP]')).toHaveClass(/panel__btn--on/);
  await k.up('o');
  await k.up('s');
  await expect(live(page).locator('.panel__btn--on')).toHaveCount(0);
  await expect(live(page)).toHaveAttribute('data-dir', '6');
  await k.up('d');
  await k.press('F4');
  await k.down('u');
  await expect(live(page).locator('[data-button=LP]')).toHaveClass(/panel__btn--on/);
  await k.up('u');
});

test('golpe de dois botões no teclado conta um acerto só, sem passar por erro', async ({ page }) => {
  await open(page, 'Confirmação no 6HK'); // 6HK > 214KK
  const k = page.keyboard;
  await k.down('d');
  await k.press('l');
  await k.up('d');
  await page.waitForTimeout(80);
  await k.down('s');
  await k.down('a');
  await k.up('s');
  await k.down('j');
  await k.down('k');
  await k.up('j');
  await k.up('k');
  await k.up('a');
  await expect(page.getByRole('status')).toContainText('Acertou');
  await expect(page.getByTestId('streak')).toHaveText('1');
  await expect(page.locator('.board__stats')).toHaveText('1/1 (100%)');
});

test('recomeçar o combo no meio conta o erro e já lê a tentativa nova', async ({ page }) => {
  await open(page);
  // o fraco emenda em fraco: o segundo 2LK sai no jogo no lugar do 2LP, e abre outra tentativa
  await page.getByRole('combobox', { name: 'Combo', exact: true }).selectOption('ryu-canto-com-od-tatsu');
  await tocar(page, [[0, 's', true], ...toque(20, 'j'), ...toque(250, 'j'), [300, 's', false]]);
  await expect(page.getByRole('status')).toContainText('Recomeçou. Antes: Botão errado');
  await expect(page.locator('.board__stats')).toHaveText('0/1 (0%)');
});

test('esbarrar num botão com o golpe correndo não recomeça; sem o golpe certo, é ele o motivo', async ({ page }) => {
  await open(page);
  const k = page.keyboard;
  await k.down('s');
  await k.press('k');
  await page.waitForTimeout(150);
  await k.press('k');
  await expect(page.getByRole('status')).toContainText('Errou: Botão errado: esperado HP, veio MK');
  await expect(page.locator('.board__stats')).toHaveText('0/1 (0%)');
  await k.press('k');
  await page.waitForTimeout(80);
  await k.down('d');
  await k.up('s');
  await k.press('o');
  await k.up('d');
  await expect(page.getByRole('status')).toContainText('Acertou');
  await expect(page.locator('.board__stats')).toHaveText('1/2 (50%)');
  await expect(steps(page).nth(1).locator('.step__time')).toHaveText(/^\d+f$/);
});

test('soltar uma das duas teclas de pular não solta a outra', async ({ page }) => {
  await open(page);
  const k = page.keyboard;
  await k.down('w');
  await k.down('Space');
  await k.up('Space');
  await expect(live(page)).toHaveAttribute('data-dir', '8');
  await k.up('w');
  await expect(live(page)).toHaveAttribute('data-dir', '5');
});

test('cima com baixo é neutro como no SF6, e dá para trocar', async ({ page }) => {
  await open(page);
  const k = page.keyboard;
  await k.down('s');
  await k.down('w');
  await expect(live(page)).toHaveAttribute('data-dir', '5');
  await k.up('w');
  await k.up('s');
  await page.getByText('Calibrar teclas e botões').click();
  await page.getByLabel('Cima e baixo apertados juntos').selectOption({ label: 'Cima vence' });
  await k.down('s');
  await k.down('w');
  await expect(live(page)).toHaveAttribute('data-dir', '8');
  await k.up('w');
  await k.up('s');
  await page.reload();
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByText('Calibrar teclas e botões').click();
  await expect(page.getByLabel('Cima e baixo apertados juntos')).toHaveValue('up');
});

test('o painel não cria rolagem lateral em janela estreita', async ({ page }) => {
  await open(page);
  await page.setViewportSize({ width: 360, height: 740 });
  await expect(live(page)).toBeVisible();
  const [scroll, client] = await page.locator('.main').evaluate((el) => [el.scrollWidth, el.clientWidth]);
  expect(scroll).toBeLessThanOrEqual(client);
  const box = (await live(page).boundingBox())!;
  expect(box.x + box.width).toBeLessThanOrEqual(360);
});
