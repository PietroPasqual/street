import { expect, test, type Page } from './fixtures';

const nav = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name, exact: true }).click();
const rolagem = (page: Page) => page.evaluate(() => document.querySelector('.main')!.scrollTop);

test('voltar ao elenco mantém a busca e a altura da lista', async ({ page }) => {
  await page.setViewportSize({ width: 1000, height: 600 });
  await page.goto('/');
  await nav(page, 'Personagens');
  await page.getByRole('button', { name: /^Akuma/ }).scrollIntoViewIfNeeded();
  const antes = await rolagem(page);
  expect(antes).toBeGreaterThan(200);
  await page.getByRole('button', { name: /^Akuma/ }).click();
  await expect(page.locator('.detail__name')).toHaveText('Akuma');
  await expect.poll(() => rolagem(page)).toBe(0);
  await page.getByRole('button', { name: 'Voltar ao elenco' }).click();
  await expect.poll(() => rolagem(page)).toBeGreaterThan(antes - 40);
  expect(await rolagem(page)).toBeLessThan(antes + 40);

  // com busca: o termo continua no campo
  await page.getByLabel('Buscar personagem').fill('agarr');
  const achados = await page.locator('.roster .tile__name').allTextContents();
  await page.getByRole('button', { name: new RegExp(`^${achados[0]}`) }).click();
  await page.getByRole('button', { name: 'Voltar ao elenco' }).click();
  await expect(page.getByLabel('Buscar personagem')).toHaveValue('agarr');
  expect(await page.locator('.roster .tile__name').allTextContents()).toEqual(achados);

  // clicar no menu da tela em que já se está leva ao topo
  await page.getByLabel('Buscar personagem').fill('');
  await page.getByRole('button', { name: /^Akuma/ }).scrollIntoViewIfNeeded();
  await nav(page, 'Personagens');
  await expect.poll(() => rolagem(page)).toBe(0);
});

test('filtros de combos continuam lá depois de ir treinar', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Combos');
  await page.getByLabel('Dificuldade').selectOption({ label: 'Difícil' });
  await page.getByLabel('Só os que faltam').check();
  const contagem = await page.locator('.count p').innerText();
  await page.getByRole('button', { name: 'Treinar' }).first().click();
  await expect(page.getByRole('heading', { name: 'Treino', level: 1 })).toBeVisible();
  await nav(page, 'Combos');
  await expect(page.getByLabel('Dificuldade')).toHaveValue('3');
  await expect(page.getByLabel('Só os que faltam')).toBeChecked();
  await expect(page.locator('.count p')).toHaveText(contagem);
});

test('trocar de jogo esquece a busca do outro jogo', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Personagens');
  await page.getByLabel('Buscar personagem').fill('ryu');
  await page.getByRole('button', { name: 'Trocar jogo' }).click();
  await page.getByRole('list', { name: 'Jogos' }).getByRole('button', { name: /Guilty Gear/ }).click();
  const pular = page.getByRole('button', { name: 'Pular' });
  if (await pular.isVisible().catch(() => false)) await pular.click();
  await nav(page, 'Personagens');
  await expect(page.getByLabel('Buscar personagem')).toHaveValue('');
});

test('a lista de combos volta no mesmo cartão depois de ir treinar', async ({ page }) => {
  await page.setViewportSize({ width: 1000, height: 700 });
  await page.goto('/');
  await nav(page, 'Combos');
  const alvo = 'guile-medios-em-flash-kick';
  const primeiro = () =>
    page.evaluate(() => {
      const top = document.querySelector('.main')!.getBoundingClientRect().top;
      // o primeiro cartão inteiro à vista
      return [...document.querySelectorAll('.combo')].find((e) => e.getBoundingClientRect().top >= top - 1)?.getAttribute('data-anchor');
    });
  // deixa o cartão no topo da lista e espera os cartões em volta assentarem
  await expect
    .poll(async () => {
      await page.locator(`.combo[data-anchor="${alvo}"]`).evaluate((e) => e.scrollIntoView({ block: 'start' }));
      await page.waitForTimeout(150);
      return primeiro();
    })
    .toBe(alvo);
  await page.locator(`.combo[data-anchor="${alvo}"]`).getByRole('button', { name: 'Treinar' }).click();
  await expect(page.getByRole('heading', { name: 'Treino', level: 1 })).toBeVisible();
  await nav(page, 'Combos');
  await expect.poll(primeiro).toBe(alvo);
});
