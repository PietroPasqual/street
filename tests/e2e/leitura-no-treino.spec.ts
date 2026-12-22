import { expect, test, type Page } from './fixtures';
import { fimDoGolpe, poke, tocar, toque, type Toque } from './teclas';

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

  await k.up('s');
  await expect(page.getByRole('status')).toContainText('Errou');
  await fimDoGolpe(page);
  await poke(page);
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

test('dois botões juntos aparecem os dois no histórico, mesmo chegando um depois do outro', async ({ page }) => {
  await open(page);
  await tocar(page, [[0, 'u', true], [3, 'i', true], [40, 'u', false], [43, 'i', false]]);
  await expect(log(page)).toHaveCount(1);
  await expect(log(page).first()).toContainText(/LP\s*MP/);
});

/** Aperta e solta, com tempo para o app separar um golpe do seguinte. */
const abrirCombo = async (page: Page, lutador: string, combo: string) => {
  await open(page);
  await page.getByLabel('Personagem').selectOption({ label: lutador });
  await page.getByRole('combobox', { name: 'Combo', exact: true }).selectOption({ label: combo });
};

test('Drive Rush conta: sai com a tecla de Parry, e sem ele o combo não passa', async ({ page }) => {
  await abrirCombo(page, 'Ryu', 'Rasteira com Drive Rush');
  // 2MK, 5LK > 214MK: igual nas duas tentativas; só o Drive Rush muda
  const resto = (t: number): Toque[] => [
    [t, 's', true],
    ...toque(t + 20, 'k'),
    [t + 50, 's', false],
    // o 5LK espera o 2MK acabar
    ...toque(t + 700, 'j'),
    [t + 820, 's', true],
    [t + 845, 'a', true],
    [t + 870, 's', false],
    ...toque(t + 895, 'k'),
    [t + 930, 'a', false],
  ];
  await tocar(page, resto(0));
  await expect(page.getByRole('status')).not.toContainText('Acertou');

  await page.waitForTimeout(1200);
  await tocar(page, [
    [0, 'h', true],
    ...toque(40, 'd'),
    ...toque(100, 'd'),
    [160, 'h', false],
    ...resto(200),
  ]);
  await expect(page.getByRole('status')).toContainText('Acertou');
  await expect(steps(page).nth(0)).toHaveAttribute('data-status', 'ok');
});

test('combo aéreo: o primeiro golpe precisa do pulo', async ({ page }) => {
  await abrirCombo(page, 'Cammy', 'Pulo básico');
  // j.HP e, no chão, 5HP > 236HK: igual nas duas tentativas
  const golpes = (t: number): Toque[] => [
    ...toque(t, 'o'),
    ...toque(t + 330, 'o'),
    [t + 460, 's', true],
    [t + 480, 'd', true],
    [t + 500, 's', false],
    ...toque(t + 520, 'l'),
    [t + 555, 'd', false],
  ];
  // j.HP sem pular
  await tocar(page, golpes(0));
  await expect(page.getByRole('status')).not.toContainText('Acertou');

  await page.waitForTimeout(1200);
  await tocar(page, [...toque(0, 'w'), ...golpes(380)]);
  await expect(page.getByRole('status')).toContainText('Acertou');
});
