import { expect, test, type Page } from './fixtures';
import { calls, desktop, emitir, type Forma } from './casca';

// A barra da janela é do app, no lugar da do Windows: arrasta, maximiza, minimiza, fecha e leva à tela cheia.
const barra = (page: Page) => page.getByRole('banner', { name: 'Janela' });
const pedidos = async (page: Page) => (await calls(page, 'window_action')).map((a) => a!.action);
const tela = (page: Page, nome: string) => page.getByRole('navigation').getByRole('button', { name: nome, exact: true });

const abrir = async (page: Page, forma: Forma = { maximized: false, fullscreen: false }) => {
  await desktop(page, { window_shape: forma });
  await page.goto('/');
  await expect(page.getByRole('navigation')).toBeVisible();
};

test('no navegador não há barra da janela, e a marca fica no menu', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByRole('complementary').locator('.brand')).toBeVisible();
  await expect(barra(page)).toHaveCount(0);
  await expect(page.locator('html')).not.toHaveClass(/framed/);
});

test('cada botão da barra pede à casca o que diz', async ({ page }) => {
  await abrir(page);
  await expect(page.locator('.brand')).toBeHidden();
  for (const nome of ['Tela cheia', 'Minimizar', 'Maximizar', 'Fechar']) await barra(page).getByRole('button', { name: nome }).click();
  await expect.poll(() => pedidos(page)).toEqual(['fullscreen', 'minimize', 'maximize', 'close']);
});

test('maximizada, o botão restaura', async ({ page }) => {
  await abrir(page, { maximized: true, fullscreen: false });
  await expect(barra(page).getByRole('button', { name: 'Restaurar' })).toBeVisible();
  await emitir(page, 'window:shape', { maximized: false, fullscreen: false });
  await expect(barra(page).getByRole('button', { name: 'Maximizar' })).toBeVisible();
  await expect(barra(page).getByRole('button', { name: 'Restaurar' })).toHaveCount(0);
});

test('arrastar a barra move a janela, e dois cliques a maximizam', async ({ page }) => {
  await abrir(page);
  const marca = barra(page).getByText('Hit Confirm');
  await marca.click();
  expect(await pedidos(page)).toEqual(['drag']);
  await marca.dblclick();
  expect(await pedidos(page)).toEqual(['drag', 'drag', 'maximize']);
  await marca.click({ button: 'right' });
  expect(await pedidos(page)).toHaveLength(3);
});

test('F11 entra na tela cheia: a barra sai da frente, avisa como voltar e reaparece no topo', async ({ page }) => {
  await abrir(page);
  await page.mouse.move(400, 400);
  await page.keyboard.press('F11');
  await expect.poll(() => pedidos(page)).toEqual(['fullscreen']);
  await emitir(page, 'window:shape', { maximized: false, fullscreen: true });
  await expect(page.locator('.toast')).toContainText('Para sair: F11 ou o topo da tela');
  await expect(page.locator('html')).not.toHaveClass(/framed/);
  const y = async () => (await barra(page).boundingBox())!.y;
  await expect.poll(y).toBeLessThan(-30);

  await page.mouse.move(400, 1);
  await expect.poll(y).toBe(0);
  await expect(barra(page).getByRole('button', { name: 'Maximizar' })).toHaveCount(0);
  await page.mouse.move(400, 400);
  await expect.poll(y).toBeLessThan(-30);
  // arrastar não faz sentido aqui
  await page.mouse.move(400, 1);
  await barra(page).getByText('Hit Confirm').click();
  expect(await pedidos(page)).toEqual(['fullscreen']);

  await barra(page).getByRole('button', { name: 'Sair da tela cheia' }).click();
  await expect.poll(() => pedidos(page)).toEqual(['fullscreen', 'fullscreen']);
  await emitir(page, 'window:shape', { maximized: true, fullscreen: false });
  await expect(page.locator('html')).toHaveClass(/framed/);
  await page.mouse.move(400, 400);
  await expect.poll(y).toBe(0);
});

test('na tela cheia o teclado também traz a barra de volta', async ({ page }) => {
  await abrir(page, { maximized: false, fullscreen: true });
  await expect(page.locator('html')).not.toHaveClass(/framed/);
  // quem abriu o app já na tela cheia não pediu nada: sem aviso
  await expect(page.locator('.toast')).toHaveCount(0);
  await page.keyboard.press('Shift+Tab');
  await expect(barra(page).getByRole('button', { name: 'Fechar' })).toBeFocused();
  await expect.poll(async () => (await barra(page).boundingBox())!.y).toBe(0);
});

test('a barra diz a tela em que se está e perde vida a cada combo aprendido', async ({ page }) => {
  await abrir(page);
  const relogio = barra(page).locator('.titlebar__round');
  const vida = barra(page).locator('.life--p2');
  await expect(relogio).toHaveText('Início');
  await expect(vida).toHaveAttribute('style', /--v: 1\.000/);
  await tela(page, 'Personagens').click();
  await page.locator('[data-anchor="ryu"] .tile').click();
  await expect(relogio).toHaveText('Ryu');
  await expect(vida).toHaveAttribute('data-tip', /^Ryu: 0 de \d+ combos aprendidos$/);
  await page.getByRole('button', { name: 'Marcar como aprendido' }).first().click();
  await expect(vida).toHaveAttribute('data-tip', /^Ryu: 1 de /);
  expect(Number((await vida.getAttribute('style'))!.match(/--v: ([\d.]+)/)![1])).toBeLessThan(1);
});

test('com outra janela na frente a barra se apaga', async ({ page }) => {
  await abrir(page);
  await page.evaluate(() => window.dispatchEvent(new Event('blur')));
  await expect(barra(page)).toHaveClass(/titlebar--away/);
  await page.evaluate(() => window.dispatchEvent(new Event('focus')));
  await expect(barra(page)).not.toHaveClass(/titlebar--away/);
});

for (const [w, h] of [[720, 600], [911, 552], [1280, 800], [1920, 1040]]) {
  test(`a barra não cobre nada e tudo dela cabe (${w}x${h})`, async ({ page }) => {
    await page.setViewportSize({ width: w, height: h });
    await abrir(page);
    const { height } = (await barra(page).boundingBox())!;
    const topo = async (seletor: string) => (await page.locator(seletor).first().boundingBox())!.y;
    expect(await topo('.sidebar')).toBeGreaterThanOrEqual(height);
    expect(await topo('.main')).toBeGreaterThanOrEqual(height);
    expect(await page.evaluate(() => [document.documentElement.scrollHeight - innerHeight, document.documentElement.scrollWidth - innerWidth])).toEqual([0, 0]);

    // nada da barra passa por cima do vizinho nem sai da janela
    const caixas = await barra(page)
      .locator('.titlebar__brand, .life, .titlebar__round, .titlebar__game, .winbtn')
      .evaluateAll((els) => els.map((e) => e.getBoundingClientRect()).filter((r) => r.width > 0).map((r) => [r.left, r.right]));
    for (let i = 1; i < caixas.length; i++) expect(caixas[i][0]).toBeGreaterThanOrEqual(caixas[i - 1][1] - 0.5);
    expect(caixas.at(-1)![1]).toBeLessThanOrEqual(w);

    await tela(page, 'Combos').click();
    await page.locator('.combo').first().getByRole('button', { name: 'Copiar' }).click();
    await page.getByRole('button', { name: 'Backup' }).click();
    const janela = page.getByRole('dialog', { name: 'Backup' });
    expect((await janela.boundingBox())!.y).toBeGreaterThanOrEqual(height);
    // com um diálogo aberto, a janela continua obedecendo; o app atrás dele, não
    await barra(page).getByRole('button', { name: 'Minimizar' }).click();
    await expect.poll(() => pedidos(page)).toEqual(['minimize']);
    await expect(janela).toBeVisible();
    await expect(page.locator('.shell')).toHaveAttribute('inert', '');
  });
}

test('a gaveta do combo começa embaixo da barra', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await abrir(page);
  await tela(page, 'Treino').click();
  await page.getByRole('button', { name: 'Notas e legenda' }).click();
  const gaveta = page.locator('.drawer');
  await expect(gaveta).toBeVisible();
  const { height } = (await barra(page).boundingBox())!;
  expect((await gaveta.boundingBox())!.y).toBeGreaterThanOrEqual(height);
});

test('a janela compacta não tem barra nem tela cheia', async ({ page }) => {
  await abrir(page);
  await tela(page, 'Treino').click();
  await page.getByRole('button', { name: 'Janela compacta' }).click();
  await page.setViewportSize({ width: 560, height: 110 });
  await expect(page.getByTestId('hud')).toBeVisible();
  await expect(barra(page)).toBeHidden();
  await page.keyboard.press('F11');
  expect(await pedidos(page)).toEqual([]);
});
