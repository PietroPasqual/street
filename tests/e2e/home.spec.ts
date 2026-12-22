import { expect, test, type Page } from './fixtures';

const nav = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name, exact: true }).click();

test.beforeEach(async ({ page }) => {
  await page.goto('/');
  await page.evaluate(() => localStorage.clear());
  await page.goto('/');
});

test('mostra o progresso de combos', async ({ page }) => {
  await nav(page, 'Combos');
  await page.getByRole('button', { name: 'Marcar como aprendido' }).first().click();
  await nav(page, 'Início');
  await expect(page.getByText(/^1 de \d+ combos aprendidos$/)).toBeVisible();
  const bar = page.getByRole('progressbar', { name: 'Combos aprendidos' });
  await expect(bar).toHaveAttribute('aria-valuenow', '1');
});

test('continua do último personagem', async ({ page }) => {
  await nav(page, 'Personagens');
  await page.getByRole('button', { name: /^Ryu/ }).click();
  await nav(page, 'Início');
  await page.getByRole('button', { name: 'Continuar com Ryu' }).click();
  await expect(page.getByRole('heading', { name: 'Ryu', level: 1 })).toBeVisible();
  await page.reload();
  await expect(page.getByRole('button', { name: 'Continuar com Ryu' })).toBeVisible();
});

test('sem histórico não há botão de continuar, e os atalhos continuam', async ({ page }) => {
  await expect(page.getByRole('button', { name: /^Continuar com/ })).toHaveCount(0);
  for (const name of ['Configurar meu controle', 'Escolher personagem', 'Treinar combos']) {
    await expect(page.getByRole('button', { name })).toBeVisible();
  }
});

test('sem histórico, o destaque leva ao elenco', async ({ page }) => {
  await page.getByRole('button', { name: 'Escolher meu lutador' }).click();
  await expect(page.getByRole('heading', { name: 'Personagens', level: 1 })).toBeVisible();
});

test('com histórico, o destaque mostra o lutador e a cor dele', async ({ page }) => {
  await nav(page, 'Personagens');
  await page.getByRole('button', { name: /^Chun-Li/ }).click();
  await nav(page, 'Início');
  await expect(page.locator('.hero__monogram')).toHaveText('Chun-Li');
  await expect(page.getByText('Você parou em Chun-Li')).toBeVisible();
  // a sequência do Hadoken sai de cena para dar lugar ao lutador
  await expect(page.locator('.hero__seq')).toBeHidden();
  const ambient = await page.locator('main').evaluate((m) => getComputedStyle(m).getPropertyValue('--ambient').trim());
  expect(ambient).toMatch(/^#/);
});

test('bons para começar abre o lutador', async ({ page }) => {
  const picks = page.getByRole('list', { name: 'Bons para começar' }).getByRole('button');
  await expect(picks).toHaveCount(4);
  await picks.filter({ hasText: 'Ryu' }).click();
  await expect(page.getByRole('heading', { name: 'Ryu', level: 1 })).toBeVisible();
});

test('o botão principal tem a cor de destaque do jogo', async ({ page }) => {
  const bg = await page.getByRole('button', { name: 'Escolher meu lutador' }).evaluate((el) => getComputedStyle(el, '::before').backgroundColor);
  expect(bg).toBe('rgb(0, 229, 255)');
});

test('a marca Hit Confirm aparece no menu e no título da janela', async ({ page }) => {
  await expect(page).toHaveTitle('Hit Confirm');
  await expect(page.locator('.brand')).toContainText('Hit Confirm');
  await expect(page.locator('.brand')).toContainText('para Street Fighter 6');
});

test('avançado vê lutadores difíceis', async ({ page }) => {
  await page.evaluate(() =>
    localStorage.setItem('sf6guia:progress', '{"learned":[],"notation":"arrows","level":"avancado"}'),
  );
  await page.reload();
  await expect(page.getByRole('heading', { name: 'Para o seu nível' })).toBeVisible();
  const picks = page.getByRole('list', { name: 'Para o seu nível' }).getByRole('button');
  await expect(picks).toHaveCount(4);
  await expect(picks.first()).toHaveAccessibleName(/Chun-Li|Jamie|JP/);
  await expect(page.getByRole('heading', { name: 'Bons para começar' })).toHaveCount(0);
});

test('o menu diz para qual jogo é o app', async ({ page }) => {
  await expect(page.locator('.brand__tag')).toHaveText('para Street Fighter 6');
});
