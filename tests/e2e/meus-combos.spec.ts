import { readFileSync } from 'node:fs';
import { expect, test, type Page } from './fixtures';

const lutador = async (page: Page, nome = 'Ryu') => {
  await page.getByRole('navigation').getByRole('button', { name: 'Personagens', exact: true }).click();
  await page.locator('.main').getByRole('button', { name: new RegExp(`^${nome}\\b`) }).first().click();
  await expect(page.getByRole('heading', { name: 'Meus combos' })).toBeVisible();
};
const bloco = (page: Page) => page.getByRole('region', { name: 'Meus combos' });
const escreve = async (page: Page, nome: string, golpes: string) => {
  const b = bloco(page);
  await b.getByRole('button', { name: 'Escrever um combo' }).click();
  await b.getByLabel('Nome').fill(nome);
  await b.getByLabel('Golpes no Clássico').fill(golpes);
  await b.getByRole('button', { name: 'Guardar combo' }).click();
};
const importa = (page: Page, texto: string) =>
  page.getByLabel('Importar combos').setInputFiles({ name: 'c.json', mimeType: 'application/json', buffer: Buffer.from(texto) });
const arquivo = (combos: unknown[]) => JSON.stringify({ app: 'hit-confirm', type: 'combos', version: 1, combos });

test.beforeEach(async ({ page }) => {
  await page.goto('/');
  await lutador(page);
});

test('escreve um combo, corrige, treina, muda e apaga', async ({ page }) => {
  const b = bloco(page);
  await escreve(page, 'Minha rota', '2MK > 236XX');
  await expect(b.getByRole('alert')).toContainText('Não reconheço');
  await b.getByLabel('Golpes no Clássico').fill('2mk > 236hp');
  await expect(b.locator('.own__preview .cap--btn')).toHaveText(['MK', 'HP']);
  await b.getByRole('button', { name: 'Guardar combo' }).click();
  await expect(b.locator('.combo')).toHaveCount(1);
  await expect(b.getByRole('button', { name: 'Escrever um combo' })).toBeFocused();

  // o Treino abre e lê o combo
  await b.getByRole('button', { name: 'Treinar' }).click();
  await expect(page.getByRole('combobox', { name: 'Combo', exact: true }).locator('option:checked')).toHaveText('Minha rota');
  await expect(page.getByLabel('Personagem').locator('option:checked')).toHaveText('Ryu');
  await expect(page.locator('.board')).toContainText('MK');

  await page.reload();
  await expect(page.getByRole('navigation')).toBeVisible();
  await page.keyboard.press('Control+k');
  await page.getByRole('combobox', { name: 'Buscar em tudo' }).fill('minha rota');
  await expect(page.getByRole('option', { name: 'Minha rota Ryu' })).toBeVisible();
  await page.keyboard.press('Escape');

  await lutador(page);
  await b.getByRole('button', { name: 'Marcar como aprendido' }).click();
  await expect(page.locator('.toast', { hasText: 'Minha rota: aprendido' })).toBeVisible();
  await b.getByRole('button', { name: 'Editar' }).click();
  await b.getByLabel('Nome').fill('Rota melhor');
  await b.getByRole('button', { name: 'Guardar combo' }).click();
  await expect(b.locator('.combo__name')).toHaveText('Rota melhor');
  await expect(b.getByRole('button', { name: 'Aprendido' })).toBeVisible();

  await b.getByRole('button', { name: 'Apagar' }).click();
  await b.getByRole('button', { name: 'Apagar mesmo?' }).click();
  await expect(b.locator('.combo')).toHaveCount(0);
  expect(await page.evaluate(() => JSON.parse(localStorage.getItem('sf6guia:progress')!).learned)).toEqual([]);
  expect(await page.evaluate(() => localStorage.getItem('hitconfirm:historico')) ?? '').not.toContain('meu-');
  // o último combo treinado não existe mais: o Treino abre em outro
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await expect(page.getByRole('combobox', { name: 'Combo', exact: true }).locator('option:checked')).not.toHaveText('');
});

test('exporta e importa: o arquivo volta igual e o que já existe não repete', async ({ page }) => {
  const b = bloco(page);
  await escreve(page, 'Rota A', '5HP > 623HP');
  await expect(b.locator('.combo')).toHaveCount(1);
  const baixa = page.waitForEvent('download');
  await b.getByRole('button', { name: 'Exportar combos' }).click();
  const d = await baixa;
  expect(d.suggestedFilename()).toBe('hit-confirm-combos-ryu.json');
  const texto = readFileSync(await d.path(), 'utf8');
  expect(texto).not.toContain('"id"');

  await importa(page, texto);
  await expect(b.locator('.backup__status')).toHaveText('Nenhum combo novo. 1 você já tinha.');
  await b.getByRole('button', { name: 'Apagar' }).click();
  await b.getByRole('button', { name: 'Apagar mesmo?' }).click();
  await importa(page, texto);
  await expect(b.locator('.backup__status')).toHaveText('1 combo entrou: 1 em Ryu.');
  await expect(b.locator('.combo__name')).toHaveText('Rota A');
});

test('arquivo malicioso ou grande não entra', async ({ page }) => {
  const b = bloco(page);
  const aviso = b.locator('.backup__status');
  await importa(page, arquivo([
    { game: 'sf6', fighter: 'ryu', name: '<img src=x onerror=alert(1)>', input: '5HP > 623HP', difficulty: 1 },
    { game: 'sf6', fighter: 'ken', name: 'Do Ken', input: '5HP > 623HP', difficulty: 1 },
    { game: 'sf6', fighter: 'ryu', name: 'Ruim', input: '<script>alert(1)</script>', difficulty: 1 },
  ]));
  await expect(aviso).toHaveText('2 combos entraram: 1 em Ryu, 1 em Ken. 1 ficou de fora:');
  await expect(b.locator('.own__refused li')).toContainText('“Ruim”: Não reconheço');
  // o nome é texto, não HTML
  await expect(b.locator('.combo__name')).toHaveText('<img src=x onerror=alert(1)>');
  await expect(b.locator('img[src="x"]')).toHaveCount(0);

  await importa(page, 'x'.repeat(70_000));
  await expect(aviso).toContainText('64 KB');
  await importa(page, '{"app":"outro"}');
  await expect(aviso).toContainText('não é de combos');
  await importa(page, arquivo(Array.from({ length: 101 }, () => ({}))));
  await expect(aviso).toContainText('O limite é 100');
  await expect(b.locator('.combo')).toHaveCount(1);
});

test('no Moderno, mostra a versão escrita ou diz que falta', async ({ page }) => {
  const b = bloco(page);
  await escreve(page, 'Rota A', '5HP > 623HP');
  await expect(b.locator('.combo')).toHaveCount(1);
  await page.getByRole('complementary').getByRole('button', { name: 'Moderno', exact: true }).click();
  await expect(b.locator('.combo__gap')).toContainText('Você não escreveu a versão Moderno');
  await b.getByRole('button', { name: 'Editar' }).click();
  await b.getByLabel('Golpes no Moderno').fill('5H > 6SP');
  await b.getByRole('button', { name: 'Guardar combo' }).click();
  await expect(b.locator('.combo__gap')).toHaveCount(0);
  await expect(b.locator('.combo .cap--btn')).toHaveText(['H', 'SP']);
});
