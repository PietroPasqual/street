import { expect, test, type Page } from '@playwright/test';

const guardado = (page: Page, game: string | null) =>
  page.addInitScript((game) => {
    if (game !== null) localStorage.setItem('hitconfirm:jogo', game);
  }, game);

const cor = (page: Page, name: string) =>
  page.locator('html').evaluate((el, name) => getComputedStyle(el).getPropertyValue(name).trim().toUpperCase(), name);

for (const [game, canvas] of [['sf6', '#080A0F'], ['tekken8', '#090810'], ['ggst', '#0B0809'], ['gbvsr', '#060E1A'], ['2xko', '#0A0C08'], ['bbcf', '#070915']] as const) {
  test(`o tema de ${game} já vale antes de o app carregar`, async ({ page }) => {
    await guardado(page, game);
    // sem o app: o que aparece é só o que o HTML e o script do tema fazem sozinhos
    await page.route('**/*.wasm', (r) => r.abort());
    await page.goto('/');
    await expect(page.locator('html')).toHaveAttribute('data-game', game);
    expect(await cor(page, '--bg-canvas')).toBe(canvas);
  });
}

test('jogo salvo com valor estranho abre no tema do Street Fighter 6', async ({ page }) => {
  const erros: string[] = [];
  page.on('pageerror', (e) => erros.push(String(e)));
  await guardado(page, 'mortal-kombat"><b>');
  await page.goto('/');
  await expect(page.locator('html')).toHaveAttribute('data-game', 'sf6');
  await expect(page.getByRole('heading', { name: 'Escolha seu jogo' })).toBeVisible();
  expect(erros).toEqual([]);
});

test('com o armazenamento bloqueado o app abre no tema do Street Fighter 6, sem erro', async ({ page }) => {
  const erros: string[] = [];
  page.on('pageerror', (e) => erros.push(String(e)));
  await page.addInitScript(() => {
    Object.defineProperty(window, 'localStorage', {
      get() {
        throw new DOMException('bloqueado', 'SecurityError');
      },
    });
  });
  await page.goto('/');
  await expect(page.locator('html')).toHaveAttribute('data-game', 'sf6');
  await expect(page.getByRole('heading', { name: 'Escolha seu jogo' })).toBeVisible();
  expect(erros).toEqual([]);
});

test('trocar de jogo troca a atmosfera sem recarregar', async ({ page }) => {
  await guardado(page, 'sf6');
  await page.addInitScript(() => {
    for (const chave of ['sf6guia:progress', 'hitconfirm:progress:tekken8', 'hitconfirm:progress:ggst'])
      localStorage.setItem(chave, '{"learned":[],"notation":"arrows","level":"iniciante"}');
  });
  await page.goto('/');
  await page.evaluate(() => ((window as unknown as { mesma: boolean }).mesma = true));
  expect(await cor(page, '--accent')).toBe('#00E5FF');

  await page.getByRole('button', { name: 'Trocar jogo' }).click();
  await page.getByRole('button', { name: /Guilty Gear -Strive-/ }).click();
  await expect(page.locator('html')).toHaveAttribute('data-game', 'ggst');
  expect(await cor(page, '--accent')).toBe('#FF2A3C');
  expect(await cor(page, '--bg-surface')).toBe('#161113');

  await page.getByRole('button', { name: 'Trocar jogo' }).click();
  await page.getByRole('button', { name: /Tekken 8/ }).click();
  await expect(page.locator('html')).toHaveAttribute('data-game', 'tekken8');
  expect(await cor(page, '--accent')).toBe('#9D7BFF');
  expect(await page.evaluate(() => (window as unknown as { mesma?: boolean }).mesma)).toBe(true);
});

test('na escolha de jogo cada cartão usa as cores do próprio jogo', async ({ page }) => {
  await guardado(page, 'sf6');
  await page.goto('/');
  await page.getByRole('button', { name: 'Trocar jogo' }).click();
  const acentos = await page
    .locator('main [data-game]')
    .evaluateAll((els) => els.map((el) => getComputedStyle(el).getPropertyValue('--accent').trim().toUpperCase()));
  expect(acentos).toEqual(['#00E5FF', '#9D7BFF', '#FF2A3C', '#F2CF7C', '#C6F135', '#6B9DFF']);
});
