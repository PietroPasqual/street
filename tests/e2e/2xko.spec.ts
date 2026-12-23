import { expect, test, type Page } from './fixtures-2xko';
import { test as limpo } from '@playwright/test';
import { tocar, toque } from './teclas';

const nav = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name, exact: true }).click();
const estado = (page: Page) => page.locator('.board__status');

/** Abre o Treino num movimento da lista. W/A/S/D; J K L M , . = L M H S1 S2 T */
async function movimento(page: Page, label: string) {
  await page.goto('/');
  await nav(page, 'Treino');
  await page.getByRole('button', { name: 'Movimentos' }).click();
  await page.getByLabel('Movimento').selectOption({ label });
}

limpo('escolher o 2XKO leva ao quiz e ao início do 2XKO', async ({ page }) => {
  await page.goto('/');
  const cartao = page.getByRole('list', { name: 'Jogos' }).getByRole('button', { name: /2XKO/ });
  await expect(cartao).toContainText('18 lutadores, combos e treino');
  await cartao.click();
  await page.getByRole('button', { name: 'Pular' }).click();
  await expect(page.locator('.brand__tag')).toHaveText('para 2XKO');
  await expect(page.locator('.sidebar__foot')).toContainText('2XKO Wiki');
  await expect(page.locator('html')).toHaveAttribute('data-game', '2xko');
  expect(await page.evaluate(() => localStorage.getItem('hitconfirm:jogo'))).toBe('2xko');
});

limpo('os cinco jogos cabem numa linha, ou em três e dois na janela estreita', async ({ page }) => {
  await page.goto('/');
  const cartoes = page.getByRole('list', { name: 'Jogos' }).getByRole('button');
  for (const [width, linhas] of [[1920, [5]], [1280, [5]], [900, [5]], [720, [3, 2]]] as const) {
    await page.setViewportSize({ width, height: 800 });
    await expect(cartoes).toHaveCount(5);
    const topos = await cartoes.evaluateAll((bs) => bs.map((b) => Math.round(b.getBoundingClientRect().top)));
    expect([...new Set(topos)].map((t) => topos.filter((x) => x === t).length), `${width}px`).toEqual([...linhas]);
    // nenhum nome passa da borda do cartão
    const sobra = await page.locator('.game__name').evaluateAll((ns) => ns.filter((n) => n.scrollWidth > n.clientWidth).map((n) => n.textContent));
    expect(sobra, `${width}px`).toEqual([]);
  }
});

test('o elenco e a página do campeão são do 2XKO e dizem a data da wiki', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Personagens');
  await expect(page.getByRole('button', { name: /^Ryu/ })).toHaveCount(0);
  await page.locator('[data-anchor="ekko"] .tile').click();
  await expect(page.getByRole('heading', { name: 'Ekko', level: 1 })).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Supers e Ultimate' })).toBeVisible();
  await expect(page.locator('main')).toContainText('2XKO Wiki, página de 25/11/2026');
  await expect(page.locator('img.detail__portrait')).toHaveAttribute('src', /art\/2xko\/portraits\/ekko\.webp/);
});

test('cada botão do 2XKO tem a própria cor', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Treino');
  const botoes = page.getByTestId('live').locator('[data-button]');
  await expect(botoes).toHaveText(['L', 'M', 'H', 'S1', 'S2', 'T']);
  const cores = await botoes.evaluateAll((bs) => bs.map((b) => getComputedStyle(b).getPropertyValue('--c')));
  expect(new Set(cores).size).toBe(6);
});

test('os combos filtram pelas barras gastas', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Combos');
  const recurso = page.getByRole('combobox', { name: /Recurso/ });
  for (const nome of ['1 barra', '2 barras', '3 barras']) await expect(recurso.locator('option', { hasText: nome })).toHaveCount(1);
  await expect(recurso.locator('option', { hasText: 'Tensão' })).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Clássico' })).toHaveCount(0);
});

test('o progresso do 2XKO fica separado', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Combos');
  await page.getByRole('button', { name: 'Marcar como aprendido' }).first().click();
  const salvo = await page.evaluate(() => ({
    xko: JSON.parse(localStorage.getItem('hitconfirm:progress:2xko') ?? '{}').learned?.length,
    sf6: localStorage.getItem('sf6guia:progress'),
  }));
  expect(salvo).toEqual({ xko: 1, sf6: null });
});

test('o Super é S1 com qualquer golpe e o Ultimate é S1 com S2', async ({ page }) => {
  await movimento(page, 'Super 1 (S1 + golpe)');
  await tocar(page, [...toque(0, 'm'), ...toque(3, 'k')]);
  await expect(estado(page)).toHaveText('Acertou!');
  await page.getByLabel('Movimento').selectOption({ label: 'Ultimate (S1 + S2)' });
  await tocar(page, [...toque(0, 'm'), ...toque(3, ',')]);
  await expect(estado(page)).toHaveText('Acertou!');
});

test('o golpe segurado recusa o toque curto', async ({ page }) => {
  await movimento(page, 'Golpe segurado (5[H])');
  await tocar(page, toque(0, 'l'));
  await expect(page.locator('main')).toContainText('Segure o botão');
  await tocar(page, [[0, 'l', true], [500, 'l', false]]);
  await expect(estado(page)).toHaveText('Acertou!');
});

test('o super pulo pede baixo e cima', async ({ page }) => {
  await movimento(page, 'Super pulo (2H > 9sj > j.H)');
  await tocar(page, [
    [0, 's', true],
    ...toque(30, 'l'),
    [90, 's', false],
    [200, 's', true],
    [235, 's', false],
    [250, 'w', true],
    [265, 'd', true],
    ...toque(420, 'l'),
    [470, 'w', false],
    [472, 'd', false],
  ]);
  await expect(estado(page)).toHaveText('Acertou!');
});

test('no modo Botões os golpes viram os botões de fábrica do controle', async ({ page }) => {
  await page.addInitScript(() =>
    localStorage.setItem('hitconfirm:progress:2xko', '{"learned":[],"notation":"buttons","device":"xbox","level":"iniciante"}'),
  );
  await page.goto('/');
  await nav(page, 'Personagens');
  await page.locator('[data-anchor="ahri"] .tile').click();
  // H é o B do Xbox
  await expect(page.locator('.combo .cap--heavy').first()).toHaveText('B');
});

test('o início avisa do fim do desenvolvimento e o guia explica o parceiro', async ({ page }) => {
  await page.goto('/');
  const lista = page.getByRole('list', { name: 'Próximas atualizações do 2XKO' });
  await expect(lista.getByText('Fim do desenvolvimento', { exact: true })).toBeVisible();
  await nav(page, 'Controles');
  await expect(page.getByRole('heading', { name: 'Clássico ou Moderno?' })).toHaveCount(0);
  await page.getByRole('tab', { name: 'Controle e Arcade Stick' }).click();
  await expect(page.locator('.keymap').first().getByText('LT / L2', { exact: true })).toBeVisible();
  await expect(page.getByText('Com o parceiro').first()).toBeVisible();
});
