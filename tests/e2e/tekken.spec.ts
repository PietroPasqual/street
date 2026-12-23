import { expect, test, type Page } from './fixtures-tekken';
import { test as limpo } from '@playwright/test';
import { tocar, toque } from './teclas';

const nav = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name, exact: true }).click();
const abrirJin = async (page: Page) => {
  await page.goto('/');
  await nav(page, 'Personagens');
  await page.getByRole('button', { name: /^Jin/ }).first().click();
  await expect(page.getByRole('heading', { name: 'Jin', level: 1 })).toBeVisible();
};

limpo('escolher o Tekken leva ao quiz e ao início do Tekken', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('list', { name: 'Jogos' }).getByRole('button', { name: /Tekken 8/ }).click();
  await expect(page.getByText('Pergunta 1 de 3')).toBeVisible();
  await page.getByRole('button', { name: 'Pular' }).click();
  await expect(page.locator('.brand__tag')).toHaveText('para Tekken 8');
  expect(await page.evaluate(() => localStorage.getItem('hitconfirm:jogo'))).toBe('tekken8');
});

test('o elenco tem os 43 lutadores do Tekken', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Personagens');
  await expect(page.getByRole('button', { name: /^Jin/ }).first()).toBeVisible();
  await expect(page.getByRole('button', { name: /^Sol Badguy/ })).toHaveCount(0);
  await expect(page.getByRole('button', { name: /^Armor King/ })).toBeVisible();
  await expect(page.getByRole('button', { name: /^Roger Jr\./ })).toBeVisible();
});

test('a página do Jin tem Heat Engagers, Rage Art e arte oficial', async ({ page }) => {
  await abrirJin(page);
  await expect(page.getByRole('heading', { name: 'Heat Engagers' })).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Rage Art e Heat Smash' })).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Golpes especiais' })).toHaveCount(0);
  await expect(page.locator('img.detail__portrait')).toHaveAttribute('src', /art\/tekken8\/portraits\/jin\.webp/);
});

test('comandos do Tekken mostram setas e os botões 1 a 4', async ({ page }) => {
  await abrirJin(page);
  await expect(page.locator('.cap--btn', { hasText: /^4$/ }).first()).toBeVisible();
  await expect(page.locator('.cap--kick').first()).toBeVisible();
  await expect(page.locator('.cap--hold').first()).toBeVisible();
  await expect(page.locator('.cap--hold').first()).toHaveAttribute('data-tip', 'Segure');
});

test('a página do Jin sobe de Fácil a Difícil', async ({ page }) => {
  await abrirJin(page);
  const niveis = await page.locator('.combo .diff').allTextContents();
  expect(niveis.indexOf('Difícil')).toBeGreaterThan(niveis.lastIndexOf('Fácil'));
  expect(niveis.lastIndexOf('Fácil')).toBeGreaterThanOrEqual(0);
});

test('combos do Tekken filtram por Heat e Parede', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Combos');
  const recurso = page.getByRole('combobox', { name: /Recurso/ });
  await expect(recurso.locator('option', { hasText: 'Heat' })).toHaveCount(1);
  await expect(recurso.locator('option', { hasText: 'Tensão' })).toHaveCount(0);
  const situacao = page.getByLabel('Situação');
  await expect(situacao.locator('option', { hasText: 'Parede' })).toHaveCount(1);
  await expect(situacao.locator('option', { hasText: 'Anti-aéreo' })).toHaveCount(0);
});

test('treino do Tekken lê os quatro botões e mostra onde quebrou', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Treino');
  await expect(page.getByTestId('live').locator('[data-button]')).toHaveText(['1', '2', '3', '4']);
  // a notação não diz o que cancela: não há treino de confirmação
  await expect(page.getByRole('button', { name: 'Confirmação' })).toHaveCount(0);
  await page.getByRole('button', { name: 'Movimentos' }).click();
  // W/A/S/D; U I = 1 2; J K = 3 4
  const wgf = (certo: boolean) =>
    tocar(page, [
      [0, 'd', true],
      [40, 'd', false],
      [80, 's', true],
      [120, 'd', true],
      ...toque(160, certo ? 'i' : 'u'),
      [220, 's', false],
      [221, 'd', false],
    ]);
  await wgf(false);
  // o golpe que abre não veio: ainda não é uma tentativa
  await expect(page.getByRole('status').filter({ hasText: 'Faça o combo.' })).toBeVisible();
  await wgf(true);
  await expect(page.locator('.board__status')).toHaveText('Acertou!');
  await expect(page.getByTestId('streak')).toHaveText('1');
  await expect(page.locator('.log__row').first()).toContainText('2');
});

test('o elétrico fora do frame diz quanto passou', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Treino');
  await page.getByRole('button', { name: 'Movimentos' }).click();
  await page.getByLabel('Movimento').selectOption({ label: 'Elétrico (EWGF)' });
  await tocar(page, [
    [0, 'd', true],
    [40, 'd', false],
    [80, 's', true],
    [120, 'd', true],
    ...toque(220, 'i'),
    [260, 's', false],
    [261, 'd', false],
  ]);
  await expect(page.locator('.board__status')).toHaveText(/Errou: Just frame: saiu \df tarde/);
});

test('a calibração do Tekken é só dele', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Treino');
  await page.getByText('Calibrar teclas e botões').click();
  await expect(page.getByTestId('binding-LP')).toHaveText(/^U · /);
  await expect(page.getByRole('row', { name: /Heat \(2\+3\)/ })).toBeVisible();
  await page.getByRole('button', { name: 'Trocar 1 (soco esquerdo)' }).click();
  await page.keyboard.press('z');
  await expect(page.getByTestId('binding-LP')).toContainText('Z');
  const chaves = await page.evaluate(() => [
    localStorage.getItem('hitconfirm:bindings:tekken8'),
    localStorage.getItem('sf6guia:bindings'),
  ]);
  expect(chaves[0]).toContain('KeyZ');
  expect(chaves[1]).toBeNull();
});

test('controles do Tekken explicam a notação', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Controles');
  await expect(page.getByRole('heading', { name: 'Clássico ou Moderno?' })).toHaveCount(0);
  await expect(page.getByText('Hitbox (leverless)').first()).toBeVisible();
  await expect(page.getByText('T! (Tornado)')).toBeVisible();
});

test('início e controle do Tekken 8: novidades anunciadas e botões padrão', async ({ page }) => {
  await page.goto('/');
  const lista = page.getByRole('list', { name: 'Próximas atualizações do Tekken 8' });
  await expect(lista.getByText('Yujiro Hanma (Baki)')).toBeVisible();
  await page.getByRole('navigation').getByRole('button', { name: 'Controles', exact: true }).click();
  await page.getByRole('tab', { name: 'Controle e Arcade Stick' }).click();
  await expect(page.getByRole('heading', { name: 'Botões padrão do jogo' })).toBeVisible();
  await expect(page.getByText('RB / R1', { exact: true })).toBeVisible();
});
