import { expect, test, type Page } from '@playwright/test';

const CHAVES = { sf6: 'sf6guia:progress', tekken8: 'hitconfirm:progress:tekken8', ggst: 'hitconfirm:progress:ggst', gbvsr: 'hitconfirm:progress:gbvsr', '2xko': 'hitconfirm:progress:2xko', bbcf: 'hitconfirm:progress:bbcf' } as const;
type Jogo = keyof typeof CHAVES;

async function combos(page: Page, jogo: Jogo) {
  await page.addInitScript(
    ({ jogo, chave }) => {
      localStorage.setItem('hitconfirm:jogo', jogo);
      if (localStorage.getItem(chave) === null)
        localStorage.setItem(chave, '{"learned":[],"notation":"arrows","level":"iniciante"}');
    },
    { jogo, chave: CHAVES[jogo] },
  );
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Combos', exact: true }).click();
}

const fita = (page: Page, id: string) => page.locator(`.combo[data-anchor="${id}"] .ribbon__scroll`);
const pontas = (page: Page, id: string) =>
  fita(page, id).evaluate((el) => {
    const s = getComputedStyle(el);
    return [parseFloat(s.getPropertyValue('--fade-l')), parseFloat(s.getPropertyValue('--fade-r'))];
  });

const LONGOS: [Jogo, string][] = [
  ['sf6', 'elena-punicao-do-mallet-smash-no-canto'],
  ['tekken8', 'armor-king-counter-no-uf-3-com-heat-burst'],
  ['ggst', 'aba-de-canto-a-canto'],
  ['gbvsr', 'metera-borboleta-e-barra-cheia-no-canto'],
  ['2xko', 'samira-estilo-no-maximo'],
  ['bbcf', 'mu-escada-no-meio'],
];

for (const [jogo, id] of LONGOS) {
  test(`em 720x560 o combo comprido de ${jogo} rola dentro da própria fita`, async ({ page }) => {
    await page.setViewportSize({ width: 720, height: 560 });
    await combos(page, jogo);
    await fita(page, id).scrollIntoViewIfNeeded();
    const medidas = await fita(page, id).evaluate((el) => [el.scrollWidth, el.clientWidth]);
    expect(medidas[0]).toBeGreaterThan(medidas[1]);
    expect(await page.locator('main').evaluate((m) => m.scrollWidth <= m.clientWidth)).toBe(true);

    // só a ponta que continua fora da tela esmaece
    await expect.poll(() => pontas(page, id)).toEqual([0, 44]);
    await fita(page, id).evaluate((el) => el.scrollTo({ left: (el.scrollWidth - el.clientWidth) / 2 }));
    await expect.poll(() => pontas(page, id)).toEqual([44, 44]);
    await fita(page, id).evaluate((el) => el.scrollTo({ left: el.scrollWidth }));
    await expect.poll(() => pontas(page, id)).toEqual([44, 0]);
  });
}

test('um combo curto não esmaece nem rola', async ({ page }) => {
  await page.setViewportSize({ width: 720, height: 560 });
  await combos(page, 'sf6');
  const medidas = await fita(page, 'ryu-confirmacao-leve').evaluate((el) => [el.scrollWidth, el.clientWidth]);
  expect(medidas[0]).toBeLessThanOrEqual(medidas[1]);
  expect(await pontas(page, 'ryu-confirmacao-leve')).toEqual([0, 0]);
});

test('link e cancelamento têm desenhos diferentes e dizem o que são', async ({ page }) => {
  await combos(page, 'sf6');
  const linha = page.locator('.combo[data-anchor="ryu-confirmacao-leve"]');
  const link = linha.locator('.joint--chain, .joint--link').first();
  const cancelamento = linha.locator('.joint--cancel').first();
  await expect(cancelamento).toHaveAttribute('aria-label', 'cancela em');
  await expect(cancelamento).toHaveAttribute('data-tip', /^Cancele: /);
  const desenho = (el: Element) => getComputedStyle(el).maskImage;
  expect(await link.evaluate(desenho)).not.toBe(await cancelamento.evaluate(desenho));
});

test('Drive Rush, Super e Punish Counter viram placas com cores próprias', async ({ page }) => {
  await combos(page, 'sf6');
  const cores = await page.evaluate(() => {
    document.querySelectorAll<HTMLElement>('.combo').forEach((c) => (c.style.contentVisibility = 'visible'));
    return ['.word--drive', '.word--super', '.word--counter'].map((s) => {
      const el = document.querySelector(s);
      const p = el && getComputedStyle(el, '::before');
      return p ? `${p.backgroundColor} ${p.backgroundImage}` : null;
    });
  });
  expect(cores.every((c) => c !== null)).toBe(true);
  expect(cores[0]).toContain('rgb(16, 185, 129)');
  expect(cores[1]).toContain('gradient');
  expect(new Set(cores).size).toBe(3);
});

test.describe('copiar', () => {
  test.use({ permissions: ['clipboard-read', 'clipboard-write'] });
  test('copiar devolve a anotação da comunidade, e não o desenho', async ({ page }) => {
    await combos(page, 'sf6');
    const copiar = page.locator('.combo[data-anchor="ryu-confirmacao-leve"]').getByRole('button', { name: 'Copiar' });
    const copiado = () => page.evaluate(() => navigator.clipboard.readText());
    await copiar.click();
    await expect.poll(copiado).toBe('↓ LK ~ ↓ LP ~ LP > ↓↙← LK');
    await page.getByRole('button', { name: 'Números' }).click();
    await copiar.click();
    await expect.poll(copiado).toBe('2LK ~ 2LP ~ 5LP > 214LK');
  });
});
