import { expect, test, type Page } from './fixtures';

const treino = async (page: Page, lutador = 'Ryu', combo?: string) => {
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByLabel('Personagem').selectOption({ label: lutador });
  if (combo) await page.getByRole('combobox', { name: 'Combo', exact: true }).selectOption({ label: combo });
};
const gaveta = (page: Page) => page.getByRole('complementary', { name: 'Notas e legenda' });
const botao = (page: Page) => page.getByRole('button', { name: 'Notas e legenda' });
const guardado = (page: Page, id: string) =>
  page.evaluate((id) => JSON.parse(localStorage.getItem('sf6guia:progress') ?? '{}').notes?.[id], id);

test('abre ao lado do Treino, fecha com Esc e devolve o foco', async ({ page }) => {
  await treino(page);
  await expect(botao(page)).toHaveAttribute('aria-expanded', 'false');
  await botao(page).click();
  await expect(gaveta(page)).toBeVisible();
  await expect(botao(page)).toHaveAttribute('aria-expanded', 'true');
  await expect(gaveta(page).getByRole('heading', { name: 'Notas e legenda' })).toBeFocused();
  // com espaço, o Treino encolhe e nada dele fica coberto
  const main = await page.locator('main').boundingBox();
  await expect.poll(async () => (await gaveta(page).boundingBox())!.x).toBeGreaterThanOrEqual(main!.x + main!.width - 1);
  await page.keyboard.press('Escape');
  await expect(gaveta(page)).toHaveCount(0);
  await expect(botao(page)).toBeFocused();
});

test('escrever na nota não vira golpe, e a nota fica guardada mesmo fechando na hora', async ({ page }) => {
  await treino(page);
  await botao(page).click();
  const nota = page.getByRole('textbox', { name: 'Notas de Ryu' });
  await nota.click();
  await page.keyboard.type('jogo de pé 5HP');
  await page.keyboard.press('Escape');
  await expect(gaveta(page)).toHaveCount(0);
  expect(await guardado(page, 'ryu')).toBe('jogo de pé 5HP');
  await expect(page.locator('.log__row')).toHaveCount(0);

  // a mesma nota aparece na página do lutador, e o botão de lá abre o campo pronto para escrever
  await page.getByRole('navigation').getByRole('button', { name: 'Personagens', exact: true }).click();
  await page.locator('[data-anchor="ryu"] .tile').click();
  await expect(page.locator('.note')).toHaveText('jogo de pé 5HP');
  await page.getByRole('button', { name: 'Editar notas' }).click();
  await expect(nota).toBeFocused();
  await expect(nota).toHaveValue('jogo de pé 5HP');
});

test('trocar de lutador com a gaveta aberta troca a nota sem misturar', async ({ page }) => {
  await treino(page);
  await botao(page).click();
  await page.getByRole('textbox', { name: 'Notas de Ryu' }).fill('nota do Ryu');
  await page.getByLabel('Personagem').selectOption({ label: 'Ken' });
  await expect(page.getByRole('textbox', { name: 'Notas de Ken' })).toHaveValue('');
  expect(await guardado(page, 'ryu')).toBe('nota do Ryu');
  expect(await guardado(page, 'ken')).toBeUndefined();
});

test('trocar de tela com a gaveta aberta não rouba o foco da tela nova', async ({ page }) => {
  await treino(page);
  await botao(page).click();
  await page.getByRole('navigation').getByRole('button', { name: 'Combos', exact: true }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Combos' })).toBeVisible();
  await expect(gaveta(page)).toBeVisible();
  await page.waitForTimeout(100);
  await expect(page.locator('main')).toBeFocused();
});

test('o aviso do passo tracejado abre a explicação daquele passo', async ({ page }) => {
  await treino(page, 'Ken');
  const combos = page.getByRole('combobox', { name: 'Combo', exact: true });
  for (const nome of await combos.locator('option').allTextContents()) {
    await combos.selectOption({ label: nome });
    if ((await page.locator('.step--unread').count()) > 0) break;
  }
  const aviso = page.locator('.step__unread').first();
  const porque = await aviso.getAttribute('data-tip');
  const alvo = await aviso.boundingBox();
  expect(Math.min(alvo!.width, alvo!.height)).toBeGreaterThanOrEqual(24);
  await aviso.click();
  await expect(gaveta(page).getByRole('heading', { name: 'Por que este passo é tracejado' })).toBeFocused();
  await expect(gaveta(page)).toContainText(porque!);
});

test('a legenda começa pelas siglas do combo na tela', async ({ page }) => {
  await treino(page, 'Ryu', 'Punição máxima no canto');
  await botao(page).click();
  const daqui = gaveta(page).locator('section', { has: page.getByRole('heading', { name: 'Neste combo' }) });
  await expect(daqui.locator('dt').first()).toBeVisible();
  const aqui = await daqui.locator('dt').allTextContents();
  const todas = await gaveta(page).locator('dt').allTextContents();
  expect(aqui.length).toBeGreaterThan(1);
  expect(new Set(todas).size).toBe(todas.length);
});

for (const [largura, altura] of [[720, 560], [360, 740]] as const) {
  test(`a ${largura}x${altura} a gaveta cabe por cima da tela, sem rolagem lateral`, async ({ page }) => {
    await page.setViewportSize({ width: largura, height: altura });
    await treino(page);
    await botao(page).click();
    await expect.poll(async () => { const c = (await gaveta(page).boundingBox())!; return Math.round(c.x + c.width); }).toBe(largura);
    expect((await gaveta(page).boundingBox())!.x).toBeGreaterThan(0);
    const sobra = await page.evaluate(() => Math.max(...['.drawer', 'main', 'html'].map((s) => { const e = document.querySelector(s)!; return e.scrollWidth - e.clientWidth; })));
    expect(sobra).toBeLessThanOrEqual(0);
  });
}

test('com movimento reduzido a gaveta some na hora', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await treino(page);
  await botao(page).click();
  await expect(gaveta(page)).toHaveCSS('animation-name', 'none');
  await page.keyboard.press('Escape');
  await expect(page.locator('.drawer')).toBeHidden({ timeout: 150 });
});
