import { expect, test, type Page } from './fixtures';

const nav = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name, exact: true });
const heading = (page: Page) => page.getByRole('heading', { level: 1 });

test.beforeEach(async ({ page }) => {
  await page.goto('/');
  await page.evaluate(() => localStorage.clear());
  await page.goto('/');
});

test('atalhos 1 a 5 trocam de tela', async ({ page }) => {
  // espera a tela abrir (antes disso nem uma pessoa conseguiria apertar)
  await expect(heading(page)).toHaveText('Treine o que importa.');
  await page.keyboard.press('3');
  await expect(heading(page)).toHaveText('Personagens');
  await page.keyboard.press('4');
  await expect(heading(page)).toHaveText('Combos');
  await page.keyboard.press('2');
  await expect(heading(page)).toHaveText('Controles');
  await page.keyboard.press('5');
  await expect(heading(page)).toHaveText('Treino');
  // no Treino as teclas são do jogo
  await page.keyboard.press('1');
  await expect(heading(page)).toHaveText('Treino');
  await nav(page, 'Início').click();
  await page.keyboard.press('Control+2');
  await expect(heading(page)).not.toHaveText('Controles');
});

test('digitar número num campo não troca de tela', async ({ page }) => {
  await nav(page, 'Personagens').click();
  await page.getByLabel('Buscar personagem').fill('');
  await page.getByLabel('Buscar personagem').press('2');
  await expect(heading(page)).toHaveText('Personagens');
});

test('o menu mostra os atalhos', async ({ page }) => {
  await expect(nav(page, 'Combos')).toHaveAttribute('aria-keyshortcuts', '4');
  await expect(nav(page, 'Combos')).toContainText('4');
});

test('o treino abre no último combo treinado', async ({ page }) => {
  await nav(page, 'Treino').click();
  await page.getByLabel('Personagem').selectOption({ label: 'Ken' });
  const combo = page.getByRole('combobox', { name: 'Combo', exact: true });
  const options = await combo.locator('option').allTextContents();
  const pick = options[options.length - 1];
  await combo.selectOption({ label: pick });
  await nav(page, 'Início').click();
  await nav(page, 'Treino').click();
  await expect(page.getByLabel('Personagem')).toHaveValue('ken');
  await expect(combo.locator('option:checked')).toHaveText(pick);
  await page.reload();
  await nav(page, 'Treino').click();
  await expect(combo.locator('option:checked')).toHaveText(pick);
});

test('espaço aperta o botão focado pelo teclado, mas não o clicado', async ({ page }) => {
  await nav(page, 'Treino').click();
  const pause = page.getByRole('button', { name: 'Pausar leitura' });
  const side = page.getByRole('button', { name: 'Estou do lado direito' });
  await side.focus();
  await page.keyboard.press('Tab');
  await expect(pause).toBeFocused();
  await page.keyboard.press('Space');
  await expect(pause).toHaveAttribute('aria-pressed', 'true');
  await page.keyboard.press('Space');
  await expect(pause).toHaveAttribute('aria-pressed', 'false');

  await side.click();
  await expect(side).toHaveAttribute('aria-pressed', 'true');
  await page.keyboard.down('Space');
  await page.keyboard.press('u');
  await page.keyboard.up('Space');
  await expect(side).toHaveAttribute('aria-pressed', 'true');
  await expect(page.getByRole('list', { name: 'Seus inputs' }).getByRole('listitem').first()).toContainText('LP');
});

test('chegar no treino pelo atalho não faz o Espaço apertar o menu', async ({ page }) => {
  await nav(page, 'Combos').click();
  await page.keyboard.press('5');
  await expect(heading(page)).toHaveText('Treino');
  await page.keyboard.down('Space');
  await page.keyboard.press('u');
  await page.keyboard.up('Space');
  await expect(heading(page)).toHaveText('Treino');
  await expect(page.getByRole('list', { name: 'Seus inputs' }).getByRole('listitem').first()).toContainText('LP');
});

for (const [id, nome] of [['jamie', 'Jamie'], ['kimberly', 'Kimberly'], ['akuma', 'Akuma'], ['elena', 'Elena']]) {
  test(`o treino lista os combos de ${nome} na ordem da página do lutador e abre no mais fácil`, async ({ page }) => {
    await nav(page, 'Personagens').click();
    await page.getByRole('main').getByRole('button', { name: new RegExp(`^${nome}`) }).first().click();
    await expect(heading(page)).toHaveText(nome);
    const ordem = (await page.locator('.combo__name').allTextContents()).map((t) => t.trim());
    expect(ordem.length).toBeGreaterThan(1);

    await nav(page, 'Treino').click();
    await page.getByLabel('Personagem').selectOption(id);
    const combo = page.getByRole('combobox', { name: 'Combo', exact: true });
    expect((await combo.locator('option').allTextContents()).map((t) => t.trim())).toEqual(ordem);
    await expect(combo.locator('option:checked')).toHaveText(ordem[0]);
  });
}

for (const [jogo, w, h, dpr] of [['sf6', 720, 560, 1], ['ggst', 720, 560, 1], ['sf6', 911, 512, 1.5], ['ggst', 911, 512, 1.5]] as const) {
  test(`o nome do combo não fica espremido ao lado dos botões (${jogo} ${w}x${h} @${dpr}x)`, async ({ browser }) => {
    const ctx = await browser.newContext({ viewport: { width: w, height: h }, deviceScaleFactor: dpr });
    await ctx.addInitScript((j) => localStorage.setItem('hitconfirm:jogo', j), jogo);
    const page = await ctx.newPage();
    await page.goto('/');
    await nav(page, 'Combos').click();
    await expect(page.locator('.combo__head').first()).toBeVisible();
    const piores = await page.$$eval('.combo__head', (heads) =>
      heads
        .map((head) => {
          const nome = head.querySelector('.combo__name')!;
          const range = document.createRange();
          range.selectNodeContents(nome);
          const linhas = new Set([...range.getClientRects()].map((r) => Math.round(r.top))).size;
          return { linhas, texto: nome.textContent!.trim() };
        })
        .filter((x) => x.linhas > 2),
    );
    expect(piores, 'nomes em mais de 2 linhas').toEqual([]);
    await ctx.close();
  });
}
