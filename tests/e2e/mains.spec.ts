import { expect, test, type Page } from './fixtures';
import { test as strive } from './fixtures-ggst';

const nav = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name, exact: true }).click();
const limpo = async (page: Page) => {
  await page.goto('/');
  // limpar antes de o app abrir faria ele começar sem jogo e gravar o progresso do Street Fighter 6
  await page.getByRole('navigation').first().waitFor();
  await page.evaluate(() => localStorage.clear());
  await page.goto('/');
};
const nomes = (page: Page) => page.locator('.roster .tile__name').allTextContents();

test('mains sobem para o topo do elenco, do treino e aparecem no início', async ({ page }) => {
  await limpo(page);
  await nav(page, 'Personagens');
  const antes = await nomes(page);
  expect(antes[0]).not.toBe('Ken');

  await page.getByRole('button', { name: 'Main: Ken' }).click();
  await page.getByRole('button', { name: 'Main: Ryu' }).click();
  await expect(page.getByRole('button', { name: 'Main: Ken' })).toHaveAttribute('aria-pressed', 'true');
  expect((await nomes(page)).slice(0, 2)).toEqual(['Ken', 'Ryu']);

  // a busca continua valendo, com o main na frente
  await page.getByLabel('Buscar personagem').fill('ry');
  expect((await nomes(page))[0]).toBe('Ryu');
  await page.getByLabel('Buscar personagem').fill('');

  // sem último combo, o treino abre no primeiro main, que tem um grupo próprio no seletor
  await nav(page, 'Treino');
  await expect(page.getByLabel('Personagem')).toHaveValue('ken');
  const grupo = page.getByLabel('Personagem').locator('optgroup[label="Mains"] option');
  await expect(grupo).toHaveText(['Ken', 'Ryu']);

  await nav(page, 'Início');
  const mains = page.getByRole('list', { name: 'Seus mains' });
  await expect(mains.getByRole('button')).toHaveCount(2);
  await expect(mains.getByRole('button').first()).toContainText('0/');
  await mains.getByRole('button', { name: /Ryu/ }).click();
  await expect(page.locator('.detail__name')).toHaveText('Ryu');

  // desmarcar na página do lutador tira o Ryu dos mains
  const estrela = page.getByRole('button', { name: 'Main', exact: true });
  await expect(estrela).toHaveAttribute('aria-pressed', 'true');
  await estrela.click();
  await expect(estrela).toHaveAttribute('aria-pressed', 'false');
  await page.reload();
  await nav(page, 'Início');
  await expect(page.getByRole('list', { name: 'Seus mains' }).getByRole('button')).toHaveCount(1);
});

test('no máximo três mains: a quarta estrela avisa em vez de marcar', async ({ page }) => {
  await limpo(page);
  await nav(page, 'Personagens');
  for (const n of ['Ryu', 'Ken', 'Luke']) await page.getByRole('button', { name: `Main: ${n}` }).click();
  const quarta = page.getByRole('button', { name: 'Main: Juri' });
  await expect(quarta).toHaveAttribute('aria-disabled', 'true');
  await expect(quarta).toHaveAttribute('data-tip', /Desmarque um/);
  await quarta.click({ force: true });
  await expect(quarta).toHaveAttribute('aria-pressed', 'false');
  expect((await nomes(page)).slice(0, 3)).toEqual(['Ryu', 'Ken', 'Luke']);
});

strive('mains são de cada jogo', async ({ page }) => {
  await limpo(page);
  await nav(page, 'Personagens');
  await page.getByRole('button', { name: 'Main: May' }).click();
  expect((await nomes(page))[0]).toBe('May');
  expect(await page.evaluate(() => JSON.parse(localStorage.getItem('hitconfirm:progress:ggst') ?? '{}').favorites)).toEqual(['may']);
  expect(await page.evaluate(() => localStorage.getItem('sf6guia:progress'))).toBeNull();
});
