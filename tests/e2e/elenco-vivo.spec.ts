import { expect, test, type Page } from './fixtures';

async function elenco(page: Page) {
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Personagens', exact: true }).click();
}

const topo = (page: Page, id: string) =>
  page.locator(`[data-anchor="${id}"] .tile`).evaluate((el) => new DOMMatrix(getComputedStyle(el).transform));
const opacidade = (page: Page, id: string) =>
  page.locator(`[data-anchor="${id}"]`).evaluate((el) => Number(getComputedStyle(el).opacity));

test('o retrato preenche o cartão e o contador diz quantos combos já foram', async ({ page }) => {
  await elenco(page);
  const cartao = page.locator('[data-anchor="ryu"] .tile');
  await expect(cartao).toContainText(/0\/\d+ combos/);
  const [c, r] = await Promise.all([cartao.boundingBox(), cartao.locator('.tile__portrait').boundingBox()]);
  expect(r!.width).toBeGreaterThanOrEqual(c!.width * 0.95);
  expect(r!.height).toBeGreaterThanOrEqual(c!.height * 0.95);
});

for (const largura of [360, 720, 1280, 2560]) {
  test(`o elenco cabe em ${largura}px sem rolar para o lado`, async ({ page }) => {
    await page.setViewportSize({ width: largura, height: 800 });
    await elenco(page);
    expect(await page.locator('main').evaluate((m) => m.scrollWidth <= m.clientWidth)).toBe(true);
    const porLinha = await page.locator('.roster__item').evaluateAll((els) => {
      const y = els[0].getBoundingClientRect().top;
      return els.filter((e) => Math.abs(e.getBoundingClientRect().top - y) < 2).length;
    });
    expect(porLinha).toBeGreaterThanOrEqual(largura === 360 ? 2 : largura === 720 ? 3 : 5);
    // o nome mais comprido não sai do cartão
    const cortados = await page.locator('.tile__name').evaluateAll((els) => els.filter((e) => e.scrollWidth > e.clientWidth + 1).length);
    expect(cortados).toBe(0);
  });
}

test('o cartão apontado sobe e os outros recuam', async ({ page }) => {
  await elenco(page);
  await page.locator('[data-anchor="guile"] .tile').hover();
  await expect.poll(async () => (await topo(page, 'guile')).m42).toBeCloseTo(-4, 1);
  await expect.poll(async () => (await topo(page, 'guile')).a).toBeCloseTo(1.03, 2);
  await expect.poll(() => opacidade(page, 'ryu')).toBeCloseTo(0.72, 2);
  expect(await opacidade(page, 'guile')).toBe(1);
  await page.mouse.move(5, 5);
  await expect.poll(() => opacidade(page, 'ryu')).toBe(1);
});

test('o foco do teclado tem o mesmo destaque do mouse', async ({ page }) => {
  await elenco(page);
  await page.getByRole('searchbox').or(page.getByLabel('Buscar personagem')).first().focus();
  await page.keyboard.press('Tab');
  await expect.poll(async () => (await topo(page, 'ryu')).m42).toBeCloseTo(-4, 1);
  await expect.poll(() => opacidade(page, 'guile')).toBeCloseTo(0.72, 2);
});

test('com movimento reduzido o cartão só acende a borda', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await elenco(page);
  const moldura = page.locator('[data-anchor="guile"] .tile__frame');
  const antes = await moldura.evaluate((el) => getComputedStyle(el).backgroundColor);
  await page.locator('[data-anchor="guile"] .tile').hover();
  await expect.poll(() => moldura.evaluate((el) => getComputedStyle(el).backgroundColor)).not.toBe(antes);
  expect((await topo(page, 'guile')).m42).toBe(0);
  expect(await opacidade(page, 'ryu')).toBe(1);
});
