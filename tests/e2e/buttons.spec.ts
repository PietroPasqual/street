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
