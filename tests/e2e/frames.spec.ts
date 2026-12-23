import { expect, test, type Page } from './fixtures';

const nav = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name, exact: true }).click();
const aba = (page: Page, name: string) => page.getByRole('tab', { name }).click();

test.beforeEach(async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Frames');
});

test('a tabela mostra os golpes do lutador e o que mudou no patch', async ({ page }) => {
  await page.getByLabel('Lutador').selectOption('lily');
  await expect(page.getByRole('status')).toContainText('2 golpes mudaram');
  await page.getByLabel('Só o que mudou no patch').check();
  const linhas = page.locator('.lab__table tbody tr');
  await expect(linhas).toHaveCount(2);
  await expect(linhas.first().locator('.lab__changed').first()).toHaveText('7 era 8');
  await page.getByLabel('Só o que mudou no patch').uncheck();
  await page.getByLabel('Buscar golpe').fill('2mk');
  await expect(linhas.first()).toContainText('Crouching Medium Kick');
  await page.getByLabel('Lutador').selectOption('ryu');
  await expect(page.getByRole('status')).toContainText('3 golpes mudaram');
  await page.getByLabel('Lutador').selectOption('cammy');
  await expect(page.getByRole('status')).toContainText('ainda não registram mudança');
});

test('o que pune: escolhe o golpe do rival ou digita o número', async ({ page }) => {
  await aba(page, 'O que pune');
  await page.getByLabel('Rival').selectOption('ken');
  await page.getByLabel('Você joga de').selectOption('ryu');
  await page.getByLabel('Golpe que você defendeu').selectOption({ label: '2HK · Low Spinning Sweep: -10' });
  const veredito = page.getByRole('status');
  await expect(veredito).toContainText('-10 · Punível');
  await expect(page.locator('.lab__move').filter({ hasText: 'HP Shoryuken' })).toContainText('7 frames');
  await expect(page.locator('.lab__combos li').first()).toBeVisible();

  await page.getByLabel('Ou quanto ele ficou negativo').fill('3');
  await expect(veredito).toContainText('-3 · Safe Ryu não tem golpe que chegue a tempo');
  await expect(page.locator('.lab__move')).toHaveCount(0);
  await page.getByLabel('Ou quanto ele ficou negativo').fill('4');
  await expect(page.locator('.lab__move')).toHaveCount(2);

  // o combo da lista abre direto no Treino
  await page.getByLabel('Ou quanto ele ficou negativo').fill('6');
  const combo = page.locator('.lab__combos li').first();
  const nome = await combo.locator('strong').innerText();
  await combo.getByRole('button', { name: 'Treinar' }).click();
  await expect(page.getByRole('combobox', { name: 'Combo', exact: true }).locator('option:checked')).toHaveText(nome);
});

test('no Moderno, só aparece o que tem comando no Moderno', async ({ page }) => {
  await aba(page, 'O que pune');
  await page.getByLabel('Você joga de').selectOption('ryu');
  await page.getByLabel('Ou quanto ele ficou negativo').fill('4');
  await expect(page.locator('.lab__move')).toHaveCount(2);
  await page.getByRole('button', { name: 'Moderno', exact: true }).click();
  // o 2LP do Ryu não existe no Moderno
  await expect(page.locator('.lab__move')).toHaveCount(1);
  await expect(page.locator('.lab__move')).toContainText('Standing Light Punch');
});

test('okizeme: a sequência deixa o golpe ativo quando o rival levanta', async ({ page }) => {
  await aba(page, 'Okizeme');
  await page.getByLabel('Você joga de').selectOption('ryu');
  await page.getByLabel('Ou a vantagem da queda').fill('3');
  await expect(page.getByRole('status')).toContainText('KD +3');
  await expect(page.locator('.lab__table tbody tr').first()).toContainText('Aperte direto');
  await page.getByLabel('Ou a vantagem da queda').fill('40');
  await expect(page.locator('.lab__table tbody tr')).toHaveCount(20);
  await page.getByRole('button', { name: /Mostrar as/ }).click();
  expect(await page.locator('.lab__table tbody tr').count()).toBeGreaterThan(20);
});

test('quiz: responde, vê o motivo e segue sem tirar a mão do teclado', async ({ page }) => {
  await aba(page, 'Plus, Safe ou Punível?');
  const carta = page.locator('.fquiz__card');
  const certa = (await carta.getAttribute('data-resposta'))!;
  await page.locator('.fquiz__option', { hasText: certa }).click();
  await expect(page.locator('.fquiz__after')).toContainText('Certo.');
  await expect(page.getByTestId('placar')).toContainText('1 de 1 certas');
  await expect(page.getByRole('button', { name: 'Próximo golpe' })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page.locator('.fquiz__after')).toBeEmpty();
  await expect(page.locator('.fquiz__option').first()).toBeFocused();

  const outra = (await carta.getAttribute('data-resposta'))!;
  const errada = ['Plus', 'Safe', 'Punível'].find((x) => x !== outra)!;
  await page.locator('.fquiz__option', { hasText: errada }).click();
  await expect(page.locator('.fquiz__after')).toContainText('Não foi dessa vez.');
  await expect(page.locator('.fquiz__option[data-state="certa"]')).toContainText(outra);
  // depois de responder, outro clique não conta
  await page.locator('.fquiz__option', { hasText: outra }).click({ force: true });
  await expect(page.getByTestId('placar')).toContainText('1 de 2 certas');
});

test('o atalho 6 e o Ctrl+K abrem os frames; o Tekken não tem a tela', async ({ page }) => {
  await nav(page, 'Início');
  await page.keyboard.press('6');
  await expect(page.getByRole('heading', { name: 'Frames', level: 1 })).toBeVisible();
  await page.keyboard.press('Control+k');
  await page.getByRole('combobox', { name: 'Buscar em tudo' }).fill('okizeme');
  await page.keyboard.press('Enter');
  await expect(page.getByRole('tab', { name: 'Okizeme' })).toHaveAttribute('aria-selected', 'true');

  await page.evaluate(() => localStorage.setItem('hitconfirm:jogo', 'tekken8'));
  await page.reload();
  await expect(page.getByRole('navigation').getByRole('button', { name: 'Frames' })).toHaveCount(0);
  await page.keyboard.press('6');
  await expect(page.getByRole('heading', { name: 'Frames', level: 1 })).toHaveCount(0);
});

test('o combo avisa que um golpe dele mudou, e diz quando não sai no Moderno', async ({ page }) => {
  await nav(page, 'Combos');
  await page.getByLabel('Personagem').selectOption('lily');
  await expect(page.locator('[data-anchor="lily-4hp-com-condor-spire-pesado"] .combo__patch')).toHaveText(
    'Mudou no patch 2.0510: 4HP: recuperação 18(20) (era 18)',
  );
  await page.getByRole('button', { name: 'Moderno', exact: true }).click();
  await page.getByLabel('Personagem').selectOption('jamie');
  await expect(page.locator('.combo__gap').first()).toHaveText('Só sai no Clássico: o Moderno não tem o 5LK.');
});

test('imprimir leva só o conteúdo, em papel branco', async ({ page }) => {
  await nav(page, 'Combos');
  await page.emulateMedia({ media: 'print' });
  await expect(page.getByRole('navigation')).toBeHidden();
  await expect(page.locator('.combo').first()).toBeVisible();
  await expect(page.locator('.combo').first().getByRole('button')).toHaveCount(0);
  expect(await page.evaluate(() => getComputedStyle(document.body).color)).toBe('rgb(0, 0, 0)');
});

test('o dano do combo segue o controle escolhido', async ({ page }) => {
  await nav(page, 'Combos');
  await page.getByLabel('Personagem').selectOption('ryu');
  const combo = page.locator('[data-anchor="ryu-poke-com-hadoken"]');
  await expect(combo).toContainText('1060 de dano');
  await page.getByRole('button', { name: 'Moderno', exact: true }).click();
  // só o Hadoken no SP perde 20%
  await expect(combo).toContainText('948 de dano');
  await expect(combo).not.toContainText('1060 de dano');
});
