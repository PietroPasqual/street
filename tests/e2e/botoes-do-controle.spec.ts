import { expect, test, type Page } from '@playwright/test';
import { folga } from './placa';

const CHAVES = { sf6: 'sf6guia:progress', tekken8: 'hitconfirm:progress:tekken8', ggst: 'hitconfirm:progress:ggst', gbvsr: 'hitconfirm:progress:gbvsr', '2xko': 'hitconfirm:progress:2xko', bbcf: 'hitconfirm:progress:bbcf' } as const;
type Jogo = keyof typeof CHAVES;

/// Abre a lista de Combos do jogo com o progresso dado (sem repor o que o teste mudar depois).
async function combos(page: Page, jogo: Jogo, progresso: object = {}) {
  await page.addInitScript(
    ({ jogo, chave, texto }) => {
      if (localStorage.getItem('hitconfirm:jogo') === null) localStorage.setItem('hitconfirm:jogo', jogo);
      if (localStorage.getItem(chave) === null) localStorage.setItem(chave, texto);
    },
    { jogo, chave: CHAVES[jogo], texto: JSON.stringify({ learned: [], notation: 'arrows', level: 'iniciante', ...progresso }) },
  );
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Combos', exact: true }).click();
}

const menu = (page: Page) => page.getByRole('complementary');
const botao = (page: Page, nome: string) => menu(page).getByRole('button', { name: nome, exact: true });
/// O que se lê nos botões com esta sigla.
const aperta = (page: Page, sigla: string) => page.locator(`.combo .chord[data-tip="${sigla}"] .cap`).first();

test('Botões troca as siglas pelos botões do Xbox, do PlayStation e do teclado', async ({ page }) => {
  await combos(page, 'sf6');
  await expect(menu(page).getByRole('group', { name: 'Aparelho' })).toHaveCount(0);
  await botao(page, 'Botões').click();
  await expect(botao(page, 'Xbox')).toHaveAttribute('aria-pressed', 'true');
  await expect(aperta(page, 'HP')).toHaveText('RB');
  // as direções seguem em setas, e nenhuma sigla de botão sobra
  await expect(page.locator('.combo .arrow').first()).toBeVisible();
  const soltas = await page.locator('.combo .input > .cap--btn').allTextContents();
  expect(soltas).toEqual([]);

  await botao(page, 'PS (PlayStation)').click();
  await expect(aperta(page, 'HP')).toHaveText('R1');
  await expect(aperta(page, 'LP')).toHaveText('quadrado');
  await expect(aperta(page, 'LP').locator('svg')).toBeVisible();

  await botao(page, 'Teclado').click();
  await expect(aperta(page, 'HP')).toHaveText('O');

  await page.reload();
  await expect(botao(page, 'Botões')).toHaveAttribute('aria-pressed', 'true');
  await expect(botao(page, 'Teclado')).toHaveAttribute('aria-pressed', 'true');
  await botao(page, 'Setas').click();
  await expect(menu(page).getByRole('group', { name: 'Aparelho' })).toHaveCount(0);
});

test('no Moderno valem os botões do Moderno', async ({ page }) => {
  await combos(page, 'sf6', { notation: 'buttons', controlMode: 'modern' });
  await expect(aperta(page, 'SP')).toHaveText('Y');
  await expect(aperta(page, 'Auto: segure a Assistência')).toHaveText('RT');
  await expect(aperta(page, 'H')).toHaveText('B');
});

test('Drive Rush, Drive Impact e os Supers também viram botões', async ({ page }) => {
  await combos(page, 'sf6', { notation: 'buttons', level: 'todos' });
  const drive = page.locator('.combo .chord[data-tip^="DR:"]').first();
  await expect(drive.locator('.cap').first()).toHaveText('LT');
  await expect(drive.locator('.arrow')).toHaveCount(2);
  await expect(aperta(page, 'DI: Drive Impact')).toHaveText('LB');
  await expect(page.locator('.combo .chord[data-tip^="SA3: "] .chord').first()).toBeVisible();
  // nenhuma ação de botão fica só na palavra
  const palavras = await page.locator('.combo .input .word').allTextContents();
  expect(palavras.filter((p) => /^(DR|DRC|DI|DP|SA\d|CA|dash)$/.test(p.trim()))).toEqual([]);

  await botao(page, 'Moderno').click();
  await botao(page, 'Teclado').click();
  await expect(drive.locator('.cap').first()).toHaveText('O');
});

test('no Strive o Roman Cancel e o Dash viram botões', async ({ page }) => {
  await combos(page, 'ggst', { notation: 'buttons', device: 'keyboard' });
  await expect(page.locator('.combo .chord[data-tip="RRC: Roman Cancel"]').first().locator('.cap')).toHaveText(['J', 'U', 'I']);
  await expect(aperta(page, 'dc: cancele o golpe com o Dash')).toHaveText('Q');
});

test('a tela Controles traz o Moderno e o NEXUS inteiros e as ações de mais de um botão', async ({ page }) => {
  await combos(page, 'sf6');
  await page.getByRole('navigation').getByRole('button', { name: 'Controles', exact: true }).click();
  const linha = (tecla: string, acao: string) =>
    page.locator('.keymap li').filter({ has: page.locator('kbd', { hasText: new RegExp(`^${tecla}$`) }) }).filter({ hasText: acao });
  await expect(page.getByRole('heading', { name: 'Teclas padrão no controle Moderno' })).toBeVisible();
  await expect(linha('O', 'Drive Parry')).toBeVisible();
  await expect(linha('D \\+ Y', 'durante um Drive Parry que deu certo')).toBeVisible();
  await page.getByRole('tab', { name: 'Controle e Arcade Stick' }).click();
  await expect(linha('LB / L1', 'Drive Impact (HP+HK)')).toBeVisible();
  await expect(linha('LT / L2', 'Drive Parry')).toBeVisible();
  await expect(linha('LT / L2', 'Agarrão')).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
});

for (const [w, h] of [[360, 740], [1280, 800]]) {
  test(`na tela Controles nenhuma tecla passa por cima do texto (${w}x${h})`, async ({ page }) => {
    await page.setViewportSize({ width: w, height: h });
    await combos(page, 'ggst');
    await page.getByRole('navigation').getByRole('button', { name: 'Controles', exact: true }).click();
    const abas = page.getByRole('tab');
    for (let i = 0; i < (await abas.count()); i++) {
      await abas.nth(i).click();
      expect((await folga(page.locator('.keymap kbd'))).filter((k) => k.sobra < 2)).toEqual([]);
      expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
    }
  });
}

test('no Strive o CLASSIC e o NEXUS têm cada um os seus botões; no teclado o NEXUS fica nas letras', async ({ page }) => {
  await combos(page, 'ggst', { notation: 'buttons', device: 'playstation' });
  const aviso = menu(page).getByText('o NEXUS segue nas letras');
  await expect(aperta(page, 'D')).toHaveText('R1');
  await expect(aperta(page, 'H')).toHaveText('círculo');
  await botao(page, 'NEXUS').click();
  await expect(aperta(page, 'SP')).toHaveText('R1');
  await expect(aperta(page, 'M')).toHaveText('triângulo');
  await expect(aperta(page, 'D')).toHaveText('xis');
  await expect(aviso).toHaveCount(0);
  await botao(page, 'Teclado').click();
  await expect(aviso).toBeVisible();
  await expect(page.locator('.combo .cap--special').first()).toHaveText('SP');
});

test('no Tekken os quatro membros viram botões e o 1+2 são dois juntos', async ({ page }) => {
  await combos(page, 'tekken8', { notation: 'buttons' });
  await expect(aperta(page, '1')).toHaveText('X');
  await expect(aperta(page, '4')).toHaveText('B');
  const dois = page.locator('.combo .chord[data-tip="1+2"]').first();
  await expect(dois.locator('.cap')).toHaveText(['X', 'Y']);
});

test('o aparelho acompanha a troca de jogo', async ({ page }) => {
  await combos(page, 'sf6', { notation: 'buttons', device: 'playstation' });
  await page.getByRole('button', { name: 'Trocar jogo' }).click();
  await page.getByRole('button', { name: /Tekken 8/ }).click();
  const pular = page.getByRole('button', { name: /Pular/ });
  await expect(pular).toBeVisible();
  await pular.click();
  await expect(botao(page, 'PS (PlayStation)')).toHaveAttribute('aria-pressed', 'true');
});

test('quem calibrou o Treino vê a própria tecla', async ({ page }) => {
  await combos(page, 'sf6', { notation: 'buttons', device: 'keyboard' });
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByText('Calibrar teclas e botões').click();
  await page.getByRole('button', { name: 'Trocar HP' }).click();
  await page.keyboard.press('m');
  await expect(page.getByTestId('binding-HP')).toContainText('M');
  await page.getByRole('navigation').getByRole('button', { name: 'Combos', exact: true }).click();
  await expect(aperta(page, 'HP')).toHaveText('M');
  await page.reload();
  await page.getByRole('navigation').getByRole('button', { name: 'Combos', exact: true }).click();
  await expect(aperta(page, 'HP')).toHaveText('M');
});

test('copiar no modo Botões leva as siglas', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await combos(page, 'sf6', { notation: 'buttons' });
  const combo = page.locator('.combo', { has: page.locator('.chord[data-tip="HP"]') }).first();
  await combo.getByRole('button', { name: /Copiar/ }).click();
  await expect(page.locator('.toast')).toContainText('Combo copiado');
  expect(await page.evaluate(() => navigator.clipboard.readText())).toContain('HP');
});

test('a busca do app também troca para botões', async ({ page }) => {
  await combos(page, 'sf6');
  await page.keyboard.press('Control+k');
  await page.keyboard.type('playstation');
  await page.keyboard.press('Enter');
  await expect(page.locator('.toast')).toContainText('Comandos em botões');
  await expect(botao(page, 'Botões')).toHaveAttribute('aria-pressed', 'true');
});

for (const [w, h] of [[360, 740], [720, 560], [1280, 800]]) {
  test(`as escolhas cabem no menu e no palco (${w}x${h})`, async ({ page }) => {
    await page.setViewportSize({ width: w, height: h });
    await combos(page, 'ggst', { notation: 'buttons', device: 'playstation' });
    await page.getByRole('navigation').getByRole('button', { name: 'Personagens', exact: true }).click();
    await page.locator('.tile').first().click();
    await expect(page.locator('.detail__banner')).toBeVisible();
    const fora = await page.locator('.segmented button').evaluateAll((bs) =>
      bs
        .filter((b) => {
          const caixa = b.parentElement!.getBoundingClientRect();
          const r = b.getBoundingClientRect();
          return r.right > caixa.right + 1 || caixa.right > innerWidth + 1;
        })
        .map((b) => b.textContent),
    );
    expect(fora).toEqual([]);
    expect((await folga(page.locator('.segmented button'))).filter((b) => b.sobra < 3)).toEqual([]);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  });
}
