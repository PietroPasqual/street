import { expect, test, type Page } from './fixtures';

type Win = { __calls: string[]; __TAURI__: unknown };
const API = 'https://api.github.com/**';

const casca = (page: Page) =>
  page.addInitScript(() => {
    const w = window as unknown as Win;
    w.__calls = [];
    w.__TAURI__ = {
      core: {
        invoke: async (cmd: string) => {
          w.__calls.push(cmd);
          return cmd === 'legacy_storage' ? { progress: null, bindings: null } : null;
        },
      },
      event: { listen: async () => () => {} },
    };
  });

/** Responde como o GitHub e conta as consultas. */
const github = async (page: Page, resposta: { status?: number; json?: unknown } | 'sem internet') => {
  const n = { consultas: 0 };
  await page.route(API, (r) => {
    n.consultas += 1;
    return resposta === 'sem internet' ? r.abort() : r.fulfill(resposta);
  });
  return n;
};
const aviso = (page: Page) => page.getByRole('button', { name: 'Ver e baixar' });

test('versão mais nova aparece no menu, abre a página e só é consultada uma vez por dia', async ({ page }) => {
  await casca(page);
  const n = await github(page, { json: { tag_name: 'v99.0.0' } });
  await page.goto('/');
  await expect(page.getByText('Saiu a versão 99.0.0.')).toBeVisible();
  await aviso(page).click();
  expect(await page.evaluate(() => (window as unknown as Win).__calls)).toContain('open_releases');
  await page.reload();
  await expect(aviso(page)).toBeVisible();
  expect(n.consultas).toBe(1);
});

test('sem versão publicada, ou com a mesma, nada aparece', async ({ page }) => {
  await casca(page);
  const n = await github(page, { status: 404, json: { message: 'Not Found' } });
  await page.goto('/');
  await expect.poll(() => n.consultas).toBe(1);
  await expect(page.getByRole('navigation')).toBeVisible();
  await expect(aviso(page)).toHaveCount(0);
});

test('sem internet, segue calado e tenta na próxima abertura', async ({ page }) => {
  await casca(page);
  const n = await github(page, 'sem internet');
  await page.goto('/');
  await expect.poll(() => n.consultas).toBe(1);
  await expect(aviso(page)).toHaveCount(0);
  await page.reload();
  await expect.poll(() => n.consultas).toBe(2);
});

test('dá para desligar na busca, e aí o app não consulta mais', async ({ page }) => {
  await casca(page);
  const n = await github(page, { json: { tag_name: 'v99.0.0' } });
  await page.goto('/');
  await expect(aviso(page)).toBeVisible();
  await page.keyboard.press('Control+k');
  await page.keyboard.type('aviso de versão');
  await page.getByRole('option', { name: /Desligar aviso de versão nova/ }).click();
  await expect(aviso(page)).toHaveCount(0);
  await page.evaluate(() => {
    const u = JSON.parse(localStorage.getItem('hitconfirm:versao') ?? '{}');
    localStorage.setItem('hitconfirm:versao', JSON.stringify({ ...u, day: 1 }));
  });
  await page.reload();
  await expect(page.getByRole('navigation')).toBeVisible();
  await page.waitForTimeout(300);
  expect(n.consultas).toBe(1);
});

test('no navegador, sem a casca, não há consulta', async ({ page }) => {
  const n = await github(page, { json: { tag_name: 'v99.0.0' } });
  await page.goto('/');
  await expect(page.getByRole('navigation')).toBeVisible();
  await page.waitForTimeout(300);
  expect(n.consultas).toBe(0);
});
