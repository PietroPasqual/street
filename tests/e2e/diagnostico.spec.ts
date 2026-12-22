import { expect, test, type Page } from './fixtures';

const abrir = async (page: Page) => {
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByLabel('Personagem').selectOption({ label: 'Ryu' });
  await page.getByRole('combobox', { name: 'Combo', exact: true }).selectOption({ label: 'Poke com Hadoken' });
};
const resumo = (page: Page) => page.getByRole('region', { name: 'Resumo da sessão' });
const colunas = (page: Page) => page.getByRole('list', { name: 'Acerto por passo' }).getByRole('listitem');
/** 2MK > 236HP; com `soco` errado, quebra no segundo passo. */
const tentar = async (page: Page, frente = 'd', soco = 'o') => {
  await page.keyboard.down('s');
  await page.keyboard.press('k');
  await page.waitForTimeout(80);
  await page.keyboard.down(frente);
  await page.keyboard.up('s');
  await page.keyboard.press(soco);
  await page.keyboard.up(frente);
  await expect(page.getByRole('status')).toContainText(soco === 'o' ? 'Acertou' : 'Errou');
  await page.waitForTimeout(150);
};

test('antes da primeira tentativa, o resumo convida a começar', async ({ page }) => {
  await abrir(page);
  await expect(resumo(page)).toContainText('Faça a primeira tentativa');
  await expect(resumo(page).locator('.bar')).toHaveCount(0);
});

test('o resumo separa os lados e aponta o passo que mais quebra', async ({ page }) => {
  await abrir(page);
  await tentar(page);
  await expect(resumo(page)).toContainText('Mais 2 tentativas');
  await tentar(page);
  await tentar(page);
  await expect(resumo(page)).toContainText('Nenhum passo quebrou nesta sessão.');

  await page.keyboard.press('F2');
  for (const soco of ['o', 'j', 'j']) await tentar(page, 'a', soco);
  await expect(resumo(page).locator('.session__verdict')).toContainText('Passo 2');
  await expect(resumo(page).locator('.session__verdict')).toContainText('33% de acerto no lado P2');
  await expect(resumo(page).locator('.mirror__half--p1 .mirror__value')).toHaveText(['100%', '3']);
  await expect(resumo(page).locator('.mirror__half--p2 .mirror__value')).toHaveText(['33%', '1']);
  await expect(colunas(page).nth(0)).not.toContainText('Gargalo');
  await expect(colunas(page).nth(1)).toContainText('Gargalo');
  await expect(colunas(page).nth(1).locator('.gauge--worst')).toContainText('P2');

  // o comprimento da barra é o número escrito
  const parte = await resumo(page).locator('.mirror__half--p2 .bar').first().evaluate((el) => {
    const f = el.querySelector('.bar__fill')!.getBoundingClientRect();
    const t = el.getBoundingClientRect();
    return Math.round((100 * (f.right - t.left)) / t.width);
  });
  expect(Math.abs(parte - 33)).toBeLessThanOrEqual(1);

  await resumo(page).getByText('Ver números').click();
  await expect(resumo(page).getByRole('row', { name: /Combo inteiro/ })).toContainText('1/3 (33%)');

  await page.getByRole('button', { name: 'Zerar' }).click();
  await expect(resumo(page)).toContainText('Faça a primeira tentativa');
});

test('trocar de combo começa outra conta', async ({ page }) => {
  await abrir(page);
  await tentar(page);
  await expect(colunas(page)).toHaveCount(2);
  await page.getByRole('combobox', { name: 'Combo', exact: true }).selectOption({ label: 'Confirmação leve' });
  await expect(resumo(page)).toContainText('Faça a primeira tentativa');
});

test('a 360 px o resumo cabe sem rolagem lateral', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 740 });
  await abrir(page);
  await tentar(page);
  await resumo(page).getByText('Ver números').click();
  expect((await resumo(page).locator('.mirror__half--p1 .bar').first().boundingBox())!.width).toBeGreaterThan(50);
  const sobra = await page.locator('main').evaluate((el) => el.scrollWidth - el.clientWidth);
  expect(sobra).toBeLessThanOrEqual(0);
});
