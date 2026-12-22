import { expect, test, type Page } from './fixtures';

const combos = async (page: Page) => {
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Combos', exact: true }).click();
  await page.locator('.combo').first().waitFor();
};
const avisos = (page: Page) => page.locator('.toast');

test('copiar avisa com o comando copiado, e o aviso some sozinho', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await combos(page);
  await page.locator('.combo').first().getByRole('button', { name: 'Copiar' }).click();
  await expect(avisos(page)).toHaveCount(1);
  await expect(avisos(page)).toContainText('Combo copiado');
  const copiado = await page.evaluate(() => navigator.clipboard.readText());
  await expect(avisos(page).locator('.toast__detail')).toHaveText(copiado);
  await expect(avisos(page)).toHaveCount(0, { timeout: 6000 });
});

test('sem acesso à área de transferência, o aviso diz o que fazer', async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'clipboard', { value: { writeText: () => Promise.reject(new Error('negado')) } });
  });
  await combos(page);
  await page.locator('.combo').first().getByRole('button', { name: 'Copiar' }).click();
  await expect(avisos(page)).toHaveClass(/toast--failed/);
  await expect(avisos(page)).toContainText('use Ctrl+C');
});

test('os avisos empilham com o mais novo na frente e no máximo três', async ({ page }) => {
  await combos(page);
  // de uma vez só: cada aviso dura 3,6 s, e num computador lento o primeiro sumiria antes do quarto clique
  await page.evaluate(() => {
    for (const b of [...document.querySelectorAll<HTMLElement>('.combo .btn--learn')].slice(0, 4)) b.click();
  });
  await expect(avisos(page)).toHaveCount(3);
  await expect(avisos(page).last()).toContainText('4 de');
  const ordem = await avisos(page).evaluateAll((els) => els.map((el) => Number(getComputedStyle(el).zIndex)));
  expect(ordem).toEqual([1, 2, 3]);
  // com o ponteiro em cima, a pilha abre e todos ficam legíveis
  await avisos(page).last().hover();
  await expect.poll(() => avisos(page).evaluateAll((els) => {
    const r = els.map((el) => el.getBoundingClientRect());
    return r.slice(1).every((b, i) => r[i].bottom <= b.top + 1);
  })).toBe(true);
});

test('um aviso que aparece no meio do clique não rouba o clique do botão embaixo dele', async ({ page }) => {
  await combos(page);
  const lista = page.locator('.combo');
  // o botão do terceiro combo vai para o canto de baixo, onde os avisos aparecem
  const botao = lista.nth(2).getByRole('button', { name: 'Marcar como aprendido' });
  // a lista se ajeita depois de rolar: repete até o botão parar no lugar
  await expect.poll(() => botao.evaluate((el) => {
    const falta = el.getBoundingClientRect().bottom - (window.innerHeight - 40);
    document.querySelector('main')!.scrollTop += falta;
    return Math.abs(falta);
  })).toBeLessThan(1);
  const b = (await botao.boundingBox())!;
  const [x, y] = [b.x + b.width / 2, b.y + b.height / 2];
  await page.mouse.move(x, y);
  await page.mouse.down();
  await lista.first().locator('.btn--learn').evaluate((el: HTMLElement) => el.click());
  await expect(avisos(page)).toHaveCount(1);
  // o aviso entra deslizando: espera ele cobrir o ponto do clique
  await expect.poll(async () => {
    const a = (await avisos(page).boundingBox())!;
    return x > a.x && x < a.x + a.width && y > a.y && y < a.y + a.height;
  }).toBe(true);
  await page.mouse.up();
  await expect(lista.nth(2).locator('.btn--learn')).toHaveAttribute('aria-pressed', 'true');
  await expect(avisos(page).last()).toContainText('2 de');
});

test('a 360 px o aviso cabe na tela', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 640 });
  await combos(page);
  await page.locator('.combo').first().getByRole('button', { name: 'Marcar como aprendido' }).click();
  const caixa = (await avisos(page).boundingBox())!;
  expect(caixa.x).toBeGreaterThanOrEqual(0);
  expect(caixa.x + caixa.width).toBeLessThanOrEqual(360);
});
