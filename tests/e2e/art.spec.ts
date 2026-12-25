import { expect, test, type Locator, type Page } from './fixtures';

const nav = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name, exact: true }).click();

async function fresh(page: Page) {
  await page.goto('/');
  await page.evaluate(() => localStorage.clear());
  await page.goto('/');
}

// imagem decorativa que carregou de verdade (o nome do lutador já está em texto ao lado)
async function expectLoaded(img: Locator) {
  await img.scrollIntoViewIfNeeded();
  await expect(img).toHaveAttribute('alt', '');
  await expect.poll(() => img.evaluate((el: HTMLImageElement) => el.complete && el.naturalWidth > 0)).toBe(true);
}

test('cada lutador do elenco mostra o retrato', async ({ page }) => {
  await fresh(page);
  await nav(page, 'Personagens');
  const portraits = page.getByRole('list', { name: 'Elenco' }).locator('img.tile__portrait');
  await expect(portraits).toHaveCount(32);
  for (const portrait of await portraits.all()) await expectLoaded(portrait);
});

test('a página do lutador tem o retrato dele', async ({ page }) => {
  await fresh(page);
  await nav(page, 'Personagens');
  await page.getByRole('button', { name: /^Chun-Li/ }).click();
  const img = page.locator('.detail__banner img.detail__portrait');
  await expect(img).toHaveAttribute('src', /chun-li\.webp$/);
  await expectLoaded(img);
});

test('o destaque do início mostra o último lutador e os cartões têm retrato', async ({ page }) => {
  await fresh(page);
  await expect(page.locator('.hero img')).toHaveCount(0);
  const picks = page.getByRole('list', { name: 'Bons para começar' }).locator('img.feature__portrait');
  await expect(picks).toHaveCount(4);
  for (const p of await picks.all()) await expectLoaded(p);
  await nav(page, 'Personagens');
  await page.getByRole('button', { name: /^Ryu/ }).click();
  await nav(page, 'Início');
  const hero = page.locator('.hero img.hero__portrait');
  await expect(hero).toHaveAttribute('src', /ryu\.webp$/);
  await expectLoaded(hero);
});

test('a lista de combos mostra o rosto ao lado do nome do lutador', async ({ page }) => {
  await fresh(page);
  await nav(page, 'Combos');
  const face = page.locator('.combo').first().locator('img.combo__face');
  await expectLoaded(face);
  await expect(face).toHaveAttribute('src', /ryu\.webp$/);
});

test('o texto da faixa não passa por cima do retrato', async ({ page }) => {
  await fresh(page);
  await nav(page, 'Personagens');
  await page.getByRole('button', { name: /^Kimberly/ }).click();
  const img = (await page.locator('.detail__portrait').boundingBox())!;
  for (const sel of ['.detail__name', '.detail__facts', '.detail__summary']) {
    const box = (await page.locator(`.detail__banner ${sel}`).boundingBox())!;
    expect(box.x + box.width, sel).toBeLessThanOrEqual(img.x + img.width * 0.2);
  }
});

test('as iniciais tomam o lugar dos retratos em todo o app, e a escolha fica', async ({ page }) => {
  await fresh(page);
  await nav(page, 'Personagens');
  await page.keyboard.press('Control+k');
  await page.getByRole('combobox').fill('iniciais');
  await page.getByRole('option', { name: 'Mostrar iniciais no lugar dos retratos' }).click();
  const elenco = page.getByRole('list', { name: 'Elenco' });
  await expect(elenco.locator('.tile__portrait.monogram')).toHaveCount(32);
  await expect(elenco.locator('.tile__portrait').first()).toHaveAttribute('aria-hidden', 'true');

  // ao abrir de novo, nenhuma imagem oficial é pedida
  const pedidas: string[] = [];
  page.on('request', (r) => r.url().includes('/art/') && pedidas.push(r.url()));
  await page.goto('/');
  await nav(page, 'Personagens');
  await page.getByRole('button', { name: /^Chun-Li/ }).click();
  await expect(page.locator('.detail__portrait')).toHaveText('CL');
  await nav(page, 'Início');
  await expect(page.locator('.hero__portrait')).toHaveText('CL');
  await nav(page, 'Combos');
  await expect(page.locator('.combo__face').first()).toHaveText('RY');
  await page.getByRole('button', { name: 'Trocar jogo' }).click();
  await expect(page.locator('.game__portrait')).toHaveText(['SF6', 'T8', 'GGST', 'GBVSR', '2XKO', 'BBCF']);
  expect(pedidas).toEqual([]);
});
