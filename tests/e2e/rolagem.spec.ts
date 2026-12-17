import { test as limpo } from '@playwright/test';
import { expect, test, type Page } from './fixtures';
import { test as strive } from './fixtures-ggst';

const nav = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name, exact: true }).click();

/** A janela em si nunca rola: quem rola é só a área de conteúdo, e só até o fim do conteúdo. */
const semRolagemDaJanela = async (page: Page) => {
  const { doc, client } = await page.evaluate(() => ({
    doc: document.scrollingElement!.scrollHeight,
    client: document.scrollingElement!.clientHeight,
  }));
  expect(doc).toBeLessThanOrEqual(client);
};

const sobra = (page: Page) =>
  page.evaluate(() => {
    const main = document.querySelector('.main')!;
    let fim = 0;
    for (const el of main.querySelectorAll('.page *')) {
      const r = el.getBoundingClientRect();
      if (r.width && r.height && getComputedStyle(el).position !== 'absolute') fim = Math.max(fim, r.bottom);
    }
    const base = main.getBoundingClientRect().top - main.scrollTop;
    // página mais curta que a tela não rola: o vazio abaixo dela não conta
    return main.scrollHeight - Math.max(fim - base, main.clientHeight);
  });

for (const tela of ['Início', 'Controles', 'Personagens', 'Combos', 'Treino']) {
  test(`${tela}: a janela não rola além do conteúdo`, async ({ page }) => {
    await page.goto('/');
    await nav(page, tela);
    await expect(page.locator('.page')).toBeVisible();
    await semRolagemDaJanela(page);
    // depois do último item, no máximo o respiro do rodapé
    expect(await sobra(page)).toBeLessThanOrEqual(48);
  });
}

for (const tela of ['Início', 'Controles', 'Personagens', 'Combos', 'Treino']) {
  strive(`${tela} do Strive: a janela não rola além do conteúdo`, async ({ page }) => {
    await page.goto('/');
    await nav(page, tela);
    await expect(page.locator('.page')).toBeVisible();
    await semRolagemDaJanela(page);
    expect(await sobra(page)).toBeLessThanOrEqual(48);
  });
}

test('página de um lutador não rola a janela nem sobra espaço', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Personagens');
  await page.getByRole('button', { name: /^Ryu/ }).click();
  await expect(page.getByRole('heading', { name: 'Ryu', level: 1 })).toBeVisible();
  await semRolagemDaJanela(page);
  expect(await sobra(page)).toBeLessThanOrEqual(48);
});

strive('página de um lutador do Strive não rola a janela nem sobra espaço', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Personagens');
  await page.getByRole('button', { name: /^Sol Badguy/ }).click();
  await expect(page.getByRole('heading', { name: 'Sol Badguy', level: 1 })).toBeVisible();
  await semRolagemDaJanela(page);
  expect(await sobra(page)).toBeLessThanOrEqual(48);
});

limpo('escolha de jogo e quiz não rolam a janela', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'Escolha seu jogo' })).toBeVisible();
  await semRolagemDaJanela(page);
  await page.getByRole('button', { name: /Guilty Gear/ }).click();
  await expect(page.getByText(/Pergunta 1 de 3/)).toBeVisible();
  await semRolagemDaJanela(page);
});

test('o início cabe numa tela de 1280x800 sem rolar', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto('/');
  await expect(page.locator('.features')).toBeVisible();
  const { scroll, client } = await page.evaluate(() => {
    const m = document.querySelector('.main')!;
    return { scroll: m.scrollHeight, client: m.clientHeight };
  });
  expect(scroll).toBeLessThanOrEqual(client);
});
