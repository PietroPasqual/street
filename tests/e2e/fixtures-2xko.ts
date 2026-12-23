import { test as base } from '@playwright/test';

export { expect, type Locator, type Page } from '@playwright/test';

/** Testes começam com o 2XKO já escolhido (e o quiz já pulado). */
export const test = base.extend({
  page: async ({ page }, use) => {
    await page.addInitScript(() => {
      if (localStorage.getItem('hitconfirm:jogo') === null) localStorage.setItem('hitconfirm:jogo', '2xko');
    });
    await use(page);
  },
});
