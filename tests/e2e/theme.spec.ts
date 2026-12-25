import { expect, test } from './fixtures';

const nav = (page: import('./fixtures').Page, name: string) =>
  page.getByRole('navigation').getByRole('button', { name, exact: true }).click();

test('foco visível no card do elenco', async ({ page }) => {
  await page.goto('/');
  await nav(page, 'Personagens');
  const first = page.getByRole('list', { name: 'Elenco' }).getByRole('button').first();
  await first.focus();
  await page.keyboard.press('Shift+Tab');
  await page.keyboard.press('Tab');
  await expect(first).toBeFocused();
  // o anel de foco precisa aparecer: no próprio card, se ele não for recortado, ou no item da lista que o envolve
  const visible = await first.evaluate((el) => {
    const ring = (n: Element) => {
      const s = getComputedStyle(n);
      return s.outlineStyle !== 'none' && parseFloat(s.outlineWidth) > 0 && s.clipPath === 'none';
    };
    return ring(el) || (el.parentElement !== null && ring(el.parentElement));
  });
  expect(visible).toBe(true);
});

test('movimento reduzido desliga animações', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/');
  const moving = await page.evaluate(() =>
    [...document.querySelectorAll('*')].filter((el) => {
      const s = getComputedStyle(el);
      const anim = s.animationName !== 'none' && parseFloat(s.animationDuration) > 0.01;
      const trans = s.transitionDuration.split(',').some((d) => parseFloat(d) > 0.01);
      return anim || trans;
    }).length,
  );
  expect(moving).toBe(0);
});

test('alto contraste mantém bordas', async ({ page }) => {
  await page.emulateMedia({ forcedColors: 'active' });
  await page.goto('/');
  await nav(page, 'Personagens');
  const style = await page.locator('.tile').first().evaluate((el) => getComputedStyle(el).borderStyle);
  expect(style).not.toBe('none');
});

test('alto contraste não borra o texto dos painéis', async ({ page }) => {
  await page.emulateMedia({ forcedColors: 'active' });
  await page.goto('/');
  expect(await page.locator('.path').first().evaluate((el) => getComputedStyle(el).filter)).toBe('none');
  await nav(page, 'Personagens');
  expect(await page.locator('.tile').first().evaluate((el) => getComputedStyle(el).filter)).toBe('none');
});

test('alto contraste mostra quanto as barras encheram', async ({ page }) => {
  await page.goto('/');
  await page.evaluate(() => localStorage.clear());
  await page.emulateMedia({ forcedColors: 'active' });
  await page.goto('/');
  await nav(page, 'Combos');
  await page.getByLabel('Personagem').selectOption({ label: 'Ryu' });
  await page.getByRole('button', { name: 'Marcar como aprendido' }).first().click();
  const bg = (sel: string) => page.locator(sel).first().evaluate((el) => getComputedStyle(el).backgroundColor);
  await nav(page, 'Início');
  expect(await bg('.meter__fill')).not.toBe(await bg('.meter'));
  await nav(page, 'Personagens');
  expect(await bg('.tile__meter > span')).not.toBe(await bg('.tile__meter'));
  await nav(page, 'Treino');
  await page.locator('.streakbar__seg').first().evaluate((el) => el.classList.add('streakbar__seg--on'));
  expect(await bg('.streakbar__seg--on')).not.toBe(await page.locator('.streakbar__seg').nth(1).evaluate((el) => getComputedStyle(el).backgroundColor));
});

for (const jogo of ['sf6', 'tekken8', 'ggst', 'gbvsr', '2xko', 'bbcf']) {
  test(`a sequência do início é de quatro teclas desenhadas (${jogo})`, async ({ page }) => {
    await page.addInitScript((g) => localStorage.setItem('hitconfirm:jogo', g), jogo);
    await page.goto('/');
    await expect(page.locator('.hero__step .cap')).toHaveCount(4);
    await expect(page.locator('.hero__step .cap--btn')).toHaveCount(1);
  });
}

for (const jogo of ['sf6', 'tekken8', 'ggst', 'gbvsr', '2xko', 'bbcf']) {
  test(`o direcional e os inputs do Treino mostram setas (${jogo})`, async ({ page }) => {
    await page.addInitScript((g) => {
      localStorage.setItem('hitconfirm:jogo', g);
      for (const k of ['sf6guia:progress', 'hitconfirm:progress:tekken8', 'hitconfirm:progress:ggst', 'hitconfirm:progress:gbvsr', 'hitconfirm:progress:2xko', 'hitconfirm:progress:bbcf'])
        localStorage.setItem(k, '{"learned":[],"notation":"arrows","level":"iniciante"}');
    }, jogo);
    await page.goto('/');
    await nav(page, 'Treino');
    await expect(page.locator('.panel__dir .arrow')).toHaveCount(8);
    await page.keyboard.down('KeyS');
    await page.keyboard.press('KeyU');
    await page.keyboard.up('KeyS');
    await expect(page.locator('.log__input .cap--dir .arrow').first()).toBeVisible();
  });
}

for (const width of [901, 960, 1020, 1100]) {
  test(`sequência do início não invade o progresso em ${width}px`, async ({ page }) => {
    await page.setViewportSize({ width, height: 800 });
    await page.goto('/');
    const last = await page.locator('.hero__step').last().boundingBox();
    const hero = await page.locator('.hero').boundingBox();
    expect(last!.x + last!.width).toBeLessThanOrEqual(hero!.x + hero!.width + 1);
    expect(await page.locator('main').evaluate((m) => m.scrollWidth <= m.clientWidth)).toBe(true);
  });
}
