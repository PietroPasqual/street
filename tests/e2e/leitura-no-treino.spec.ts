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

test('dois botões juntos aparecem os dois no histórico, mesmo chegando um depois do outro', async ({ page }) => {
  await open(page);
  await page.keyboard.down('u');
  await page.keyboard.down('i');
  await page.keyboard.up('u');
  await page.keyboard.up('i');
  await expect(log(page)).toHaveCount(1);
  await expect(log(page).first()).toContainText(/LP\s*MP/);
});

/** Aperta e solta, com tempo para o app separar um golpe do seguinte. */
const golpe = async (page: Page, tecla: string, espera = 90) => {
  await page.keyboard.down(tecla);
  await page.waitForTimeout(30);
  await page.keyboard.up(tecla);
  await page.waitForTimeout(espera);
};

const abrirCombo = async (page: Page, lutador: string, combo: string) => {
  await open(page);
  await page.getByLabel('Personagem').selectOption({ label: lutador });
  await page.getByRole('combobox', { name: 'Combo', exact: true }).selectOption({ label: combo });
};

test('Drive Rush conta: sai com a tecla de Parry, e sem ele o combo não passa', async ({ page }) => {
  await abrirCombo(page, 'Ryu', 'Rasteira com Drive Rush');
  const k = page.keyboard;
  // 2MK, 5LK > 214MK: igual nas duas tentativas; só o Drive Rush muda
  const resto = async () => {
    await k.down('s');
    await golpe(page, 'k');
    await k.up('s');
    // o 5LK espera o 2MK acabar: dentro do Drive Rush, uns 680 ms do aperto ao aperto
    await page.waitForTimeout(540);
    await golpe(page, 'j');
    await k.down('s');
    await k.down('a');
    await k.up('s');
    await k.press('k');
    await k.up('a');
  };
  await resto();
  await expect(page.getByRole('status')).not.toContainText('Acertou');

  await page.waitForTimeout(1200);
  await k.down('h');
  await page.waitForTimeout(40);
  await golpe(page, 'd', 30);
  await golpe(page, 'd', 30);
  await k.up('h');
  await resto();
  await expect(page.getByRole('status')).toContainText('Acertou');
  await expect(steps(page).nth(0)).toHaveAttribute('data-status', 'ok');
});

test('combo aéreo: o primeiro golpe precisa do pulo', async ({ page }) => {
  await abrirCombo(page, 'Cammy', 'Pulo básico');
  const k = page.keyboard;
  // 5HP > 236HK, igual nas duas tentativas
  const chao = async () => {
    await golpe(page, 'o', 120);
    await k.down('s');
    await k.down('d');
    await k.up('s');
    await k.press('l');
    await k.up('d');
  };
  // j.HP sem pular
  await golpe(page, 'o', 300);
  await chao();
  await expect(page.getByRole('status')).not.toContainText('Acertou');

  await page.waitForTimeout(1200);
  await golpe(page, 'w', 350);
  await golpe(page, 'o', 300);
  await chao();
  await expect(page.getByRole('status')).toContainText('Acertou');
});
