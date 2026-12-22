import { expect, test, type Page } from './fixtures';

const abrir = async (page: Page, combo = 'Poke com Hadoken') => {
  await page.goto('/');
  await page.evaluate(() => localStorage.removeItem('sf6guia:progress'));
  await page.goto('/');
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByLabel('Personagem').selectOption({ label: 'Ryu' });
  await page.getByRole('combobox', { name: 'Combo', exact: true }).selectOption({ label: combo });
};
const passos = (page: Page) => page.getByRole('list', { name: 'Passos do combo' }).getByRole('listitem');
const rasteira = async (page: Page) => {
  await page.keyboard.down('s');
  await page.keyboard.press('k');
};
const hadoken = async (page: Page, frente = 'd', soco = 'o') => {
  await page.waitForTimeout(80);
  await page.keyboard.down(frente);
  await page.keyboard.up('s');
  await page.keyboard.press(soco);
  await page.keyboard.up(frente);
};
const acertar = async (page: Page, frente = 'd') => {
  await rasteira(page);
  await hadoken(page, frente);
  await expect(page.getByRole('status')).toContainText('Acertou');
  await page.waitForTimeout(150);
};
const feixe = (page: Page, passo: number) =>
  passos(page).nth(passo).evaluate((el) => {
    const s = getComputedStyle(el, '::before');
    return { nome: s.animationName, fundo: s.backgroundImage };
  });

test('o feixe corre no passo da vez, acende em verde o que já foi e pula para o próximo', async ({ page }) => {
  await abrir(page);
  await expect(page.locator('.step--beam')).toHaveCount(1);
  await expect(passos(page).nth(0)).toHaveClass(/step--beam/);
  const correndo = await feixe(page, 0);
  expect(correndo.nome).toBe('beam');
  expect(correndo.fundo).toContain('conic-gradient');

  await rasteira(page);
  await expect(passos(page).nth(1)).toHaveClass(/step--beam/);
  await expect(passos(page).nth(0)).not.toHaveClass(/step--beam/);
  await expect(passos(page).nth(0)).toHaveAttribute('data-status', 'ok');
  await expect(passos(page).nth(0)).toHaveCSS('border-top-color', 'rgb(52, 211, 153)');
  await expect(passos(page).nth(0).locator('svg.tick path')).toHaveCSS('animation-name', 'tick');

  // combo fechado: o feixe volta para o passo que abre a próxima tentativa
  await page.keyboard.up('s');
  await expect(page.getByRole('status')).toContainText('Errou');
  await acertar(page);
  await expect(passos(page).nth(0)).toHaveClass(/step--beam/);
  await expect(page.locator('.step--beam')).toHaveCount(1);

  // pausado, ninguém está sendo lido
  await page.getByRole('button', { name: 'Pausar leitura' }).click();
  await expect(page.locator('.step--beam')).toHaveCount(0);
});

test('os números rolam, e o texto continua sendo o número inteiro', async ({ page }) => {
  await abrir(page);
  const rolos = page.getByTestId('streak').locator('.roll__reel');
  await expect(rolos).toHaveCount(1);
  await expect(rolos.first()).toHaveAttribute('style', /--d: 0;/);
  const duracao = await rolos.first().evaluate((el) => getComputedStyle(el, '::before').transitionDuration);
  expect(duracao).toBe('0.42s');

  await acertar(page);
  await expect(page.getByTestId('streak')).toHaveText('1');
  await expect(rolos.first()).toHaveAttribute('style', /--d: 1;/);
  await expect(rolos.first()).toHaveAttribute('aria-hidden', 'true');
  // tempo da tentativa: do primeiro ao último golpe, no mínimo a espera de 80 ms do teste
  const tempo = Number((await page.locator('.board__time .sr').textContent()) ?? '0');
  expect(tempo).toBeGreaterThanOrEqual(80);
  expect(tempo).toBeLessThan(2000);
});

test('a barra enche das duas pontas para o meio e, aos dez, vira a placa de Dominado', async ({ page }) => {
  await abrir(page);
  const acesos = () => page.locator('.streakbar__seg').evaluateAll((els) => els.map((el) => Number(el.classList.contains('streakbar__seg--on'))).join(''));
  await acertar(page);
  expect(await acesos()).toBe('1000000000');
  await acertar(page);
  expect(await acesos()).toBe('1000000001');
  await acertar(page);
  expect(await acesos()).toBe('1100000001');
  await expect(page.locator('.versus__emblem')).toHaveText('');

  for (let i = 3; i < 10; i++) await acertar(page);
  await expect(page.getByTestId('streak')).toHaveText('10');
  await expect(page.getByTestId('streak').locator('.roll__reel')).toHaveCount(2);
  expect(await acesos()).toBe('1111111111');
  const placa = page.locator('.versus__emblem');
  await expect(placa).toHaveText('Dominado');
  await expect(placa.locator('svg.tick path')).toHaveCSS('animation-name', 'tick');
  expect(await placa.evaluate((el) => getComputedStyle(el, '::before').animationName)).toBe('gleam');

  // errar desfaz a sequência e a placa
  await rasteira(page);
  await hadoken(page, 'd', 'j');
  await expect(page.getByRole('status')).toContainText('Errou');
  await expect(placa).toHaveText('');
  expect(await acesos()).toBe('0000000000');
});

test('em 5 de cada lado, cada metade conta os acertos do seu lado', async ({ page }) => {
  await abrir(page);
  await page.getByRole('button', { name: '5 de cada lado' }).click();
  const barra = page.getByRole('progressbar', { name: 'Rumo a 5 de cada lado' });
  await acertar(page);
  await acertar(page);
  await expect(barra).toHaveAttribute('aria-valuetext', 'P1: 2 de 5. P2: 0 de 5.');
  await expect(page.locator('.board__side')).toHaveText('Lado P1');

  await page.keyboard.press('F2');
  await expect(page.locator('.board__side')).toHaveText('Lado P2');
  await acertar(page, 'a');
  await expect(barra).toHaveAttribute('aria-valuetext', 'P1: 2 de 5. P2: 1 de 5.');
  await expect(barra).toHaveAttribute('aria-valuenow', '3');
  const acesos = await page.locator('.streakbar__seg').evaluateAll((els) => els.map((el) => Number(el.classList.contains('streakbar__seg--on'))).join(''));
  expect(acesos).toBe('1100000001');
});

test('passo que o app não confere é tracejado e diz por quê', async ({ page }) => {
  await abrir(page);
  await page.getByLabel('Personagem').selectOption({ label: 'Ken' });
  const combos = page.getByRole('combobox', { name: 'Combo', exact: true });
  const nomes = await combos.locator('option').allTextContents();
  let achou = false;
  for (const nome of nomes) {
    await combos.selectOption({ label: nome });
    if ((await page.locator('.step--unread').count()) > 0) {
      achou = true;
      break;
    }
  }
  expect(achou).toBe(true);
  const passo = page.locator('.step--unread').first();
  await expect(passo).toHaveCSS('border-top-style', 'dashed');
  await expect(passo).toHaveCSS('opacity', '1');
  await expect(passo.getByRole('button', { name: /Não conferido/ })).toHaveAttribute('title', /O app não confere/);
});

test('com movimento reduzido nada corre, nada rola e nada pula', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await abrir(page);
  await acertar(page);
  expect((await feixe(page, 0)).nome).toBe('none');
  const rolo = page.getByTestId('streak').locator('.roll__reel').first();
  expect(await rolo.evaluate((el) => getComputedStyle(el, '::before').transitionProperty)).toBe('none');
  await expect(passos(page).nth(0)).toHaveCSS('animation-name', 'none');
  await expect(page.getByTestId('streak')).toHaveText('1');
});
