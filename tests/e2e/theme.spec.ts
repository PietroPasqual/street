import { expect, test } from '@playwright/test';

const nav = (page: import('@playwright/test').Page, name: string) =>
  page.getByRole('navigation').getByRole('button', { name, exact: true }).click();

test('foco visível em card chanfrado', async ({ page }) => {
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
