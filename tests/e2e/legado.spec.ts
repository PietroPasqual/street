import { expect, test, type Page } from '@playwright/test';

// Casca desktop falsa: devolve o que o app antigo (Electron) tinha salvo.
async function fakeShell(page: Page, legacy: { progress: string | null; bindings: string | null }) {
  await page.addInitScript((legacy) => {
    const w = window as unknown as { __calls: string[]; __TAURI__: unknown };
    w.__calls = [];
    w.__TAURI__ = {
      core: {
        invoke: async (cmd: string) => {
          w.__calls.push(cmd);
          if (cmd === 'legacy_storage') return legacy;
          if (cmd === 'keyboard_start') return { ok: false, error: 'teste' };
          return null;
        },
      },
      event: { listen: async () => () => {} },
    };
  }, legacy);
}

const OLD_PROGRESS = JSON.stringify({ learned: ['ryu-poke-com-hadoken'], notation: 'numpad', lastCharacter: 'e-honda' });
const OLD_BINDINGS = JSON.stringify({ HP: [{ kind: 'key', code: 'KeyZ' }] });

test('na primeira abertura, traz o progresso e a calibração do app antigo', async ({ page }) => {
  await fakeShell(page, { progress: OLD_PROGRESS, bindings: OLD_BINDINGS });
  await page.goto('/');
  await expect(page.getByRole('button', { name: 'Continuar com E. Honda' })).toBeVisible();
  await page.getByRole('navigation').getByRole('button', { name: 'Treino', exact: true }).click();
  await page.getByText('Calibrar teclas e botões').click();
  await expect(page.getByTestId('binding-HP')).toContainText('Z');
  // só uma vez: depois disso o app novo é quem manda
  await page.reload();
  await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
  expect(await page.evaluate(() => (window as unknown as { __calls: string[] }).__calls.includes('legacy_storage'))).toBe(false);
});

test('não troca o que o app novo já salvou', async ({ page }) => {
  await page.addInitScript(() => {
    if (!localStorage.getItem('sf6guia:progress')) localStorage.setItem('sf6guia:progress', JSON.stringify({ learned: [], notation: 'arrows', lastCharacter: 'ryu' }));
  });
  await fakeShell(page, { progress: OLD_PROGRESS, bindings: null });
  await page.goto('/');
  await expect(page.getByRole('button', { name: 'Continuar com Ryu' })).toBeVisible();
});
