import { readFileSync } from 'node:fs';
import { expect, test, type Page } from './fixtures';

const nav = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name, exact: true }).click();
const abrir = (page: Page) => page.getByRole('button', { name: 'Backup', exact: true }).click();
const dialogo = (page: Page) => page.getByRole('dialog', { name: 'Backup' });

test('exporta, apaga tudo e importa de volta o progresso e a calibração', async ({ page }) => {
  await page.goto('/');
  await page.evaluate(() => localStorage.clear());
  await page.goto('/');
  await nav(page, 'Combos');
  await page.getByRole('button', { name: 'Marcar como aprendido' }).first().click();
  await page.getByRole('button', { name: 'Marcar como aprendido' }).first().click();
  await page.evaluate(() => localStorage.setItem('sf6guia:bindings', JSON.stringify({ HP: [{ kind: 'key', code: 'KeyZ' }] })));

  await abrir(page);
  await expect(dialogo(page)).toBeVisible();
  const baixando = page.waitForEvent('download');
  await dialogo(page).getByRole('button', { name: 'Exportar backup' }).click();
  const arquivo = await baixando;
  expect(arquivo.suggestedFilename()).toMatch(/^hit-confirm-backup-\d{4}-\d{2}-\d{2}\.json$/);
  const caminho = await arquivo.path();
  const json = JSON.parse(readFileSync(caminho, 'utf8'));
  expect(json.app).toBe('hit-confirm');
  expect(json.data['sf6guia:progress'].learned).toHaveLength(2);
  await expect(dialogo(page).getByRole('status')).toContainText('Backup baixado');

  // "formatou o PC"
  await page.evaluate(() => localStorage.clear());
  await page.goto('/');
  await expect(page.locator('.progress__count')).toContainText('0 de');
  await abrir(page);
  await dialogo(page).locator('input[type=file]').setInputFiles(caminho);
  const confirmar = dialogo(page).locator('.backup__confirm');
  await expect(confirmar).toContainText('Street Fighter 6: 2 combos aprendidos');
  await expect(confirmar).toContainText('Calibração de teclas e botões');
  await confirmar.getByRole('button', { name: 'Importar e substituir' }).click();

  await expect(page.locator('.progress__count')).toContainText('2 de');
  expect(await page.evaluate(() => localStorage.getItem('sf6guia:bindings'))).toContain('KeyZ');
});

test('arquivo que não é backup é recusado sem mexer em nada', async ({ page }) => {
  await page.goto('/');
  await abrir(page);
  await dialogo(page).locator('input[type=file]').setInputFiles({ name: 'x.json', mimeType: 'application/json', buffer: Buffer.from('{"a":1}') });
  await expect(dialogo(page).getByRole('alert')).toHaveText('Esse arquivo não é um backup do Hit Confirm.');
  await expect(dialogo(page).locator('.backup__confirm')).toHaveCount(0);
  await dialogo(page).getByRole('button', { name: 'Fechar' }).click();
  await expect(dialogo(page)).toBeHidden();
});

test('no app desktop o backup vai direto para a pasta Downloads', async ({ page }) => {
  await page.addInitScript(() => {
    const w = window as unknown as { __calls: [string, unknown][]; __TAURI__: unknown };
    w.__calls = [];
    w.__TAURI__ = {
      core: {
        invoke: async (cmd: string, args: unknown) => {
          w.__calls.push([cmd, args]);
          if (cmd === 'legacy_storage') return { progress: null, bindings: null };
          if (cmd === 'save_backup') return 'C:\\Users\\voce\\Downloads\\hit-confirm-backup-2026-12-17.json';
          return null;
        },
      },
      event: { listen: async () => () => {} },
    };
  });
  await page.goto('/');
  await abrir(page);
  await dialogo(page).getByRole('button', { name: 'Exportar backup' }).click();
  await expect(dialogo(page).getByRole('status')).toHaveText('Backup salvo em C:\\Users\\voce\\Downloads\\hit-confirm-backup-2026-12-17.json.');
  const args = await page.evaluate(() => (window as unknown as { __calls: [string, { date: string; contents: string }][] }).__calls.find(([c]) => c === 'save_backup')?.[1]);
  expect(args?.date).toMatch(/^\d{4}-\d{2}-\d{2}$/);
  expect(JSON.parse(args!.contents).app).toBe('hit-confirm');
});
