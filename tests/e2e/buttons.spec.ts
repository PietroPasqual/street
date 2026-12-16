import { expect, test, type Locator, type Page } from '@playwright/test';

const nav = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name, exact: true }).click();
const css = (l: Locator, prop: string) => l.evaluate((el, p) => getComputedStyle(el).getPropertyValue(p), prop);

async function fresh(page: Page) {
  await page.goto('/');
  await page.evaluate(() => localStorage.clear());
  await page.goto('/');
}

async function openTraining(page: Page) {
  await nav(page, 'Treino');
  await page.getByLabel('Personagem').selectOption({ label: 'Ryu' });
  await page.getByRole('combobox', { name: 'Combo', exact: true }).selectOption({ label: 'Poke com Hadoken' });
}

async function expectNewButton(b: Locator) {
  await expect(b).toHaveClass(/\bbtn\b/);
  expect(await css(b, 'background-image')).toBe('none');
  expect(await css(b, 'box-shadow')).toContain('0px 4px 0px');
}

test('botões de ação são do sistema novo', async ({ page }) => {
  await fresh(page);
  await nav(page, 'Combos');
  await page.getByLabel('Personagem').selectOption({ label: 'Ryu' });
  await expectNewButton(page.getByRole('button', { name: 'Treinar', exact: true }).first());
  await expectNewButton(page.getByRole('button', { name: 'Marcar como aprendido' }).first());
  await openTraining(page);
  await expectNewButton(page.getByRole('button', { name: 'Estou do lado direito' }));
  await expectNewButton(page.getByRole('button', { name: 'Pausar leitura' }));
});

test('ligado muda de cor', async ({ page }) => {
  await fresh(page);
  await openTraining(page);
  const pause = page.getByRole('button', { name: 'Pausar leitura' });
  await pause.click();
  await page.mouse.move(0, 0);
  await expect(pause).toHaveAttribute('aria-pressed', 'true');
  expect(await css(pause, 'background-color')).not.toBe(await css(page.getByRole('button', { name: 'Estou do lado direito' }), 'background-color'));
});

test('continuar é o principal', async ({ page }) => {
  await fresh(page);
  await nav(page, 'Personagens');
  await page.getByRole('button', { name: /^Ryu/ }).click();
  await nav(page, 'Início');
  await expect(page.getByRole('button', { name: 'Continuar com Ryu' })).toHaveClass(/\bbtn--primary\b/);
});

test('hover sobe e movimento reduzido não', async ({ page }) => {
  await fresh(page);
  await nav(page, 'Combos');
  const b = page.getByRole('button', { name: 'Treinar', exact: true }).first();
  await b.hover();
  await expect.poll(() => css(b, 'transform')).not.toBe('none');
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.mouse.move(0, 0);
  await b.hover();
  expect(await css(b, 'transform')).toBe('none');
});

test('alto contraste mantém borda dos botões', async ({ page }) => {
  await page.emulateMedia({ forcedColors: 'active' });
  await fresh(page);
  await nav(page, 'Combos');
  expect(await css(page.getByRole('button', { name: 'Treinar', exact: true }).first(), 'border-top-style')).not.toBe('none');
});

test('teclas sem degradê e com base', async ({ page }) => {
  await fresh(page);
  await nav(page, 'Combos');
  await page.getByLabel('Personagem').selectOption({ label: 'Ryu' });
  const bad = await page.locator('.cap').evaluateAll((els) =>
    els
      .map((el) => getComputedStyle(el))
      .filter((s) => s.backgroundImage !== 'none' || !s.boxShadow.includes('0px 3px 0px')).length,
  );
  expect(bad).toBe(0);
});

test('força do golpe distinguível pelo fundo', async ({ page }) => {
  await fresh(page);
  await nav(page, 'Combos');
  const bg = (sel: string) => css(page.locator(sel).first(), 'background-color');
  const [l, m, h] = [await bg('.cap--l.cap--punch'), await bg('.cap--m.cap--punch'), await bg('.cap--h.cap--punch')];
  expect(new Set([l, m, h]).size).toBe(3);
});

test('aperto mais novo afunda no histórico', async ({ page }) => {
  await fresh(page);
  await openTraining(page);
  await page.keyboard.press('u');
  const row = page.getByRole('list', { name: 'Seus inputs' }).getByRole('listitem').first();
  await expect(row).toHaveClass(/\blog__row--new\b/);
  const cap = row.locator('.cap').first();
  expect(await css(cap, 'animation-name')).toBe('press');
  expect(parseFloat(await css(cap, 'animation-duration'))).toBeLessThanOrEqual(0.15);
  await page.emulateMedia({ reducedMotion: 'reduce' });
  expect(await css(cap, 'animation-name')).toBe('none');
});

test('clique devagar na borda de cima do botão não se perde', async ({ page }) => {
  await fresh(page);
  await openTraining(page);
  const pause = page.getByRole('button', { name: 'Pausar leitura' });
  const box = (await pause.boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + 1);
  await page.mouse.down();
  await page.waitForTimeout(150);
  await page.mouse.up();
  await expect(pause).toHaveAttribute('aria-pressed', 'true');
});

test('o P grande do início tem a mesma base das setas', async ({ page }) => {
  await page.goto('/');
  expect(await css(page.locator('.input--large .cap--btn').first(), 'box-shadow')).toContain('0px 7px 0px');
});

test('com movimento reduzido o botão ainda mostra que foi apertado', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await fresh(page);
  await nav(page, 'Combos');
  const b = page.getByRole('button', { name: 'Treinar', exact: true }).first();
  await b.hover();
  const before = await css(b, 'box-shadow');
  await page.mouse.down();
  const held = await css(b, 'box-shadow');
  await page.mouse.up();
  expect(held).not.toBe(before);
});
