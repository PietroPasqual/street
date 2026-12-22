import { expect, test, type Page } from './fixtures';

const menu = (page: Page, tela: string) =>
  page.getByRole('navigation').getByRole('button', { name: tela, exact: true }).click();
const paleta = (page: Page) => page.getByRole('dialog', { name: 'Buscar em tudo' });
const campo = (page: Page) => page.getByRole('combobox', { name: 'Buscar em tudo' });
const buscar = async (page: Page, texto: string) => {
  await page.getByRole('button', { name: 'Buscar em tudo' }).waitFor();
  // com a busca anterior ainda fechando, o atalho fecharia em vez de abrir
  await expect(paleta(page)).toHaveCount(0);
  await page.keyboard.press('Control+k');
  await expect(campo(page)).toBeFocused();
  await page.keyboard.type(texto);
};

test('Ctrl+K abre com o foco no campo; Esc e Ctrl+K fecham e devolvem o foco', async ({ page }) => {
  await page.goto('/');
  await menu(page, 'Combos');
  const busca = page.getByLabel('Buscar', { exact: true });
  await busca.focus();
  for (const tecla of ['Escape', 'Control+k']) {
    await page.keyboard.press('Control+k');
    await expect(campo(page)).toBeFocused();
    await page.keyboard.press(tecla);
    await expect(paleta(page)).toHaveCount(0);
    await expect(busca).toBeFocused();
  }
  await page.getByRole('button', { name: 'Buscar em tudo' }).click();
  await expect(campo(page)).toBeFocused();
});

test('sem mouse: digitar o nome e dar Enter abre o lutador', async ({ page }) => {
  await page.goto('/');
  await buscar(page, 'camm');
  await expect(page.getByRole('option').first()).toHaveAttribute('aria-selected', 'true');
  await page.keyboard.press('Enter');
  await expect(paleta(page)).toHaveCount(0);
  await expect(page.getByRole('heading', { level: 1, name: 'Cammy' })).toBeVisible();
});

test('as setas andam em volta da lista e o campo diz qual opção está escolhida', async ({ page }) => {
  await page.goto('/');
  await buscar(page, 'hado');
  const opcoes = page.getByRole('option');
  const total = await opcoes.count();
  expect(total).toBeGreaterThan(2);
  await page.keyboard.press('ArrowUp');
  await expect(opcoes.nth(total - 1)).toHaveAttribute('aria-selected', 'true');
  await expect(campo(page)).toHaveAttribute('aria-activedescendant', `paleta-${total - 1}`);
  await page.keyboard.press('ArrowDown');
  await expect(opcoes.nth(0)).toHaveAttribute('aria-selected', 'true');
  await expect(page.locator('[role=option][aria-selected=true]')).toHaveCount(1);
});

test('escolher um golpe leva até a linha dele, marcada e à vista', async ({ page }) => {
  await page.goto('/');
  await buscar(page, 'hadoken');
  const golpe = page.getByRole('option').filter({ hasText: 'Hadoken' }).filter({ hasText: 'Ryu' }).first();
  await golpe.click();
  await expect(page.getByRole('heading', { level: 1, name: 'Ryu' })).toBeVisible();
  const linha = page.locator('tr[data-found]');
  await expect(linha).toHaveCount(1);
  await expect(linha).toContainText('Hadoken');
  await expect(linha).toBeInViewport();
});

test('mecânica vira um filtro à vista na tela Combos, e cada jogo tem as suas', async ({ page }) => {
  await page.goto('/');
  await buscar(page, 'punish');
  await page.keyboard.press('Enter');
  await expect(page.getByRole('heading', { level: 1, name: 'Combos' })).toBeVisible();
  const filtro = page.getByLabel('Mecânica');
  await expect(filtro.locator('option:checked')).toHaveText('Punish Counter');
  const filtrados = Number((await page.locator('.count p').first().textContent())?.match(/\d+/)?.[0]);
  await filtro.selectOption({ label: 'Qualquer' });
  const todos = Number((await page.locator('.count p').first().textContent())?.match(/\d+/)?.[0]);
  expect(filtrados).toBeGreaterThan(0);
  expect(filtrados).toBeLessThan(todos);
  // apelido em inglês da comunidade
  await buscar(page, 'corner');
  await expect(paleta(page).getByRole('option').first()).toContainText('Canto');
});

test('troca de setas para números e de jogo sem sair do teclado', async ({ page }) => {
  await page.goto('/');
  await buscar(page, 'números');
  await page.keyboard.press('Enter');
  await expect(page.getByRole('button', { name: 'Números' })).toHaveAttribute('aria-pressed', 'true');
  await expect(page.locator('.toast')).toContainText('Comandos em números');
  await buscar(page, 'strive');
  await page.keyboard.press('Enter');
  await expect(page.locator('html')).toHaveAttribute('data-game', 'ggst');
});

test('busca sem resultado diz isso e oferece a lista de combos', async ({ page }) => {
  await page.goto('/');
  await buscar(page, 'zzzz');
  await expect(page.getByText('Nada com esse nome em Street Fighter 6.')).toBeVisible();
  await page.keyboard.press('Enter');
  await expect(page.getByLabel('Buscar', { exact: true })).toHaveValue('zzzz');
});

test('no quiz e na escolha de jogo não há busca', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Trocar jogo' }).click();
  await page.keyboard.press('Control+k');
  await expect(paleta(page)).toHaveCount(0);
});

test('no Treino, Ctrl+K não conta como chute; calibrando, a tecla é da calibração', async ({ page }) => {
  await page.goto('/');
  await menu(page, 'Treino');
  await buscar(page, 'ryu');
  await page.keyboard.press('Escape');
  await expect(paleta(page)).toHaveCount(0);
  await expect(page.locator('.log__row')).toHaveCount(0);

  await page.getByText('Calibrar teclas e botões').click();
  await page.getByRole('button', { name: 'Trocar HP' }).click();
  await page.keyboard.press('Control+k');
  await expect(paleta(page)).toHaveCount(0);
  await expect(page.getByTestId('binding-HP')).toContainText('Ctrl');
  // com o Ctrl no jogo, ele e o K são golpes
  await page.keyboard.press('Control+k');
  await expect(paleta(page)).toHaveCount(0);
  await expect(page.locator('.log__row').first()).toBeVisible();
});

test('a 360 px a busca cabe na tela', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 640 });
  await page.goto('/');
  await buscar(page, 'hadoken');
  const caixa = await paleta(page).boundingBox();
  expect(caixa!.x).toBeGreaterThanOrEqual(0);
  expect(caixa!.x + caixa!.width).toBeLessThanOrEqual(360);
  const sobra = await page.locator('.palette__list').evaluate((el) => el.scrollWidth - el.clientWidth);
  expect(sobra).toBeLessThanOrEqual(0);
});
