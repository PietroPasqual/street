import { expect, test, type Page } from './fixtures';

// Registra os intervalos ativos e permite falsificar controles (a API de gamepad não tem como ser simulada de outro jeito).
test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    const w = window as unknown as { __iv: Map<number, number>; __pads: unknown[] };
    w.__iv = new Map();
    w.__pads = [];
    const set = window.setInterval.bind(window);
    const clear = window.clearInterval.bind(window);
    window.setInterval = ((fn: TimerHandler, ms?: number, ...a: unknown[]) => {
      const id = set(fn, ms, ...a);
      w.__iv.set(id, ms ?? 0);
      return id;
    }) as typeof window.setInterval;
    window.clearInterval = ((id?: number) => {
      if (id !== undefined) w.__iv.delete(id);
      clear(id);
    }) as typeof window.clearInterval;
    navigator.getGamepads = () => w.__pads as Gamepad[];
  });
});

const intervals = (page: Page) => page.evaluate(() => [...(window as unknown as { __iv: Map<number, number> }).__iv.values()]);

const fakePad = (id: string, pressed: number[] = []) => ({
  id, index: 0, connected: true, mapping: 'standard', timestamp: 0,
  buttons: Array.from({ length: 17 }, (_, i) => ({ pressed: pressed.includes(i), touched: false, value: pressed.includes(i) ? 1 : 0 })),
  axes: [0, 0, 0, 0],
});

async function setPads(page: Page, pads: unknown[]) {
  await page.evaluate((p) => {
    (window as unknown as { __pads: unknown[] }).__pads = p;
    window.dispatchEvent(new Event('gamepadconnected'));
  }, pads);
}

async function openTraining(page: Page) {
  await page.goto('/');
  await page.evaluate(() => localStorage.clear());
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByLabel('Personagem').selectOption({ label: 'Ryu' });
  await page.getByRole('combobox', { name: 'Combo', exact: true }).selectOption({ label: 'Poke com Hadoken' });
}

test('sem controle não há consulta rápida', async ({ page }) => {
  await openTraining(page);
  await page.waitForTimeout(100);
  expect((await intervals(page)).filter((ms) => ms < 100)).toEqual([]);
});

test('controle conectado volta a consulta rápida', async ({ page }) => {
  await openTraining(page);
  await setPads(page, [fakePad('Controle A')]);
  await expect.poll(async () => (await intervals(page)).some((ms) => ms <= 10)).toBe(true);
  await expect(page.getByText(/Controle A/)).toBeVisible();
});

test('relógio só corre durante a tentativa', async ({ page }) => {
  await openTraining(page);
  expect(await intervals(page)).not.toContain(150);
  await page.keyboard.down('s');
  await page.keyboard.press('k');
  await expect.poll(() => intervals(page)).toContain(150);
  await page.keyboard.up('s');
  await expect(page.getByRole('status')).toContainText('Errou');
  await expect.poll(() => intervals(page)).not.toContain(150);
});

test('segundo controle também conta', async ({ page }) => {
  await openTraining(page);
  await setPads(page, [fakePad('Controle A'), fakePad('Controle B')]);
  await page.waitForTimeout(50);
  await setPads(page, [fakePad('Controle A'), fakePad('Controle B', [2])]);
  await page.waitForTimeout(50);
  await setPads(page, [fakePad('Controle A'), fakePad('Controle B')]);
  await expect(page.getByRole('list', { name: 'Seus inputs' }).getByRole('listitem').first()).toContainText('LP');
});

test('visual mais barato de desenhar', async ({ page }) => {
  await page.goto('/');
  expect(await page.evaluate(() => getComputedStyle(document.body).backgroundAttachment)).not.toBe('fixed');
  expect(await page.locator('.hero__step').first().evaluate((el) => getComputedStyle(el).animationIterationCount)).toBe('3');
  await page.getByRole('navigation').getByRole('button', { name: 'Personagens', exact: true }).click();
  expect(await page.locator('.tile').first().evaluate((el) => getComputedStyle(el).filter)).toBe('none');
  await page.getByRole('navigation').getByRole('button', { name: 'Combos', exact: true }).click();
  expect(await page.locator('.combo').first().evaluate((el) => getComputedStyle(el).filter)).toBe('none');
});

test('a lista de combos não desenha os cards fora da tela', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Combos', exact: true }).click();
  const cards = page.locator('.combo');
  await expect(cards.first()).toBeVisible();
  // o navegador pula layout e pintura dos cards longe da tela (content-visibility: auto)
  const pulados = await cards.evaluateAll((els) => els.filter((el) => !el.firstElementChild!.checkVisibility({ contentVisibilityAuto: true })).length);
  expect(pulados).toBeGreaterThan(150);
  // e continuam lá: rolar até o último mostra o card
  await cards.last().scrollIntoViewIfNeeded();
  await expect(cards.last()).toBeInViewport();
  await expect.poll(() => cards.last().evaluate((el) => el.firstElementChild!.checkVisibility({ contentVisibilityAuto: true }))).toBe(true);
});
