import { expect, test, type Page } from './fixtures';

const nav = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name, exact: true }).click();

test.beforeEach(async ({ page }) => {
  await page.goto('/');
});

test('início mostra os três atalhos', async ({ page }) => {
  for (const name of ['Configurar meu controle', 'Escolher personagem', 'Treinar combos']) {
    await expect(page.getByRole('button', { name })).toBeVisible();
  }
});

test('controles alterna entre teclado, controle e hitbox', async ({ page }) => {
  await nav(page, 'Controles');
  await expect(page.getByRole('tab', { name: 'Teclado' })).toHaveAttribute('aria-selected', 'true');
  // o teclado mostra as teclas de fábrica do jogo: Drive Impact no Y, Drive Parry no H
  await expect(page.getByRole('heading', { name: 'Teclas padrão do jogo (Clássico)' })).toBeVisible();
  await expect(page.getByText('Drive Impact (HP+HK)')).toBeVisible();
  await page.getByRole('tab', { name: 'Hitbox (leverless)' }).click();
  await expect(page.getByText('Polegar', { exact: true })).toBeVisible();
  await page.getByRole('tab', { name: 'Controle e Arcade Stick' }).click();
  // o controle mostra os botões de fábrica com o nome no Xbox e no PlayStation
  await expect(page.getByRole('heading', { name: 'Botões padrão do jogo (Clássico)' })).toBeVisible();
  await expect(page.locator('.keymap').first().getByText('RB / R1')).toBeVisible();
  await expect(page.getByText('D-pad (digital)')).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Clássico ou Moderno?' })).toBeVisible();
});

test('início fala das próximas atualizações do jogo', async ({ page }) => {
  const lista = page.getByRole('list', { name: 'Próximas atualizações do Street Fighter 6' }).first();
  await expect(lista.getByText('Tifa (Final Fantasy VII)')).toBeVisible();
  await page.getByRole('button', { name: 'Ver novidades e o que muda nos combos' }).click();
  const janela = page.getByRole('dialog', { name: 'Próximas atualizações do Street Fighter 6' });
  await expect(janela.getByText('Bosch', { exact: true })).toBeVisible();
  await expect(janela.getByText('Os combos podem mudar.')).toBeVisible();
  await janela.getByRole('button', { name: 'Fechar' }).click();
  await expect(janela).toBeHidden();
});

test('lista e busca personagens', async ({ page }) => {
  await nav(page, 'Personagens');
  const cards = page.getByRole('list', { name: 'Elenco' }).getByRole('listitem');
  expect(await cards.count()).toBeGreaterThanOrEqual(18);
  await page.getByLabel('Buscar personagem').fill('ryu');
  await expect(cards).toHaveCount(1);
  await expect(cards.first()).toContainText('Ryu');
});

test('página do personagem mostra especiais e combos, e a notação alterna', async ({ page }) => {
  await nav(page, 'Personagens');
  await page.getByRole('button', { name: /^Ryu/ }).click();
  await expect(page.getByRole('heading', { name: 'Ryu', level: 1 })).toBeVisible();
  const hadoken = page.getByRole('row', { name: /^Hadoken/ }).first();
  await expect(hadoken).toContainText('↓↘→');
  // nas setas, a meia-lua é um desenho só, com o nome no título
  await expect(hadoken.locator('.motion[data-tip="Meia-lua para frente"] svg')).toHaveCount(1);
  await expect(hadoken.locator('svg.arrow')).toHaveCount(1);
  const shoryuken = page.getByRole('row', { name: /^Shoryuken/ }).first();
  await expect(shoryuken.locator('.motion[data-tip="Shoryuken"]')).toBeVisible();
  await page.getByRole('group', { name: 'Mostrar comandos em' }).getByRole('button', { name: 'Números' }).click();
  await expect(hadoken).toContainText('236');
  await expect(page.getByRole('heading', { name: 'Combos', exact: true })).toBeVisible();
});

test('marcar combo como aprendido persiste após recarregar', async ({ page }) => {
  await nav(page, 'Combos');
  await page.getByLabel('Personagem').selectOption('ryu');
  const first = page.getByRole('button', { name: 'Marcar como aprendido' }).first();
  await first.click();
  await expect(page.getByRole('button', { name: 'Aprendido', exact: true }).first()).toHaveAttribute('aria-pressed', 'true');
  await page.reload();
  await nav(page, 'Combos');
  await page.getByLabel('Personagem').selectOption('ryu');
  await expect(page.getByRole('button', { name: 'Aprendido', exact: true })).toHaveCount(1);
  await page.getByLabel('Só os que faltam').check();
  await expect(page.getByRole('button', { name: 'Aprendido', exact: true })).toHaveCount(0);
});

test('filtro sem resultado mostra orientação', async ({ page }) => {
  await nav(page, 'Combos');
  await page.getByLabel('Personagem').selectOption('ryu');
  await page.getByLabel('Dificuldade').selectOption('1');
  await page.getByLabel('Recurso').selectOption('super');
  await expect(page.getByText('Nenhum combo encontrado')).toBeVisible();
});

test('a Lily, que não tinha combos, agora mostra a escada', async ({ page }) => {
  await nav(page, 'Personagens');
  await page.getByRole('button', { name: /^Lily/ }).click();
  await expect(page.locator('.combo').first()).toBeVisible();
  await expect(page.getByText('Combos em breve')).toHaveCount(0);
});

test('abre normalmente com progresso corrompido', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('sf6guia:progress', '{{'));
  await page.goto('/');
  await expect(page.getByRole('button', { name: 'Treinar combos' })).toBeVisible();
});
