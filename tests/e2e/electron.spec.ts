import { _electron as electron, expect, test } from '@playwright/test';

test('o app desktop abre com título e navegação', async () => {
  const app = await electron.launch({ args: ['.', '--no-sandbox'] });
  const win = await app.firstWindow();
  await expect(win).toHaveTitle('SF6 Guia');
  await expect(win.getByRole('navigation').getByRole('button', { name: 'Personagens' })).toBeVisible();
  const prefs = await app.evaluate(({ BrowserWindow }) => {
    const w = BrowserWindow.getAllWindows()[0];
    // getLastWebPreferences existe em runtime, mas falta nos tipos do Electron.
    const p = (w.webContents as unknown as { getLastWebPreferences(): Electron.WebPreferences | null }).getLastWebPreferences();
    return { contextIsolation: p?.contextIsolation, nodeIntegration: p?.nodeIntegration, sandbox: p?.sandbox };
  });
  expect(prefs).toEqual({ contextIsolation: true, nodeIntegration: false, sandbox: true });
  expect(await win.evaluate(() => typeof (globalThis as { require?: unknown }).require)).toBe('undefined');
  await app.close();
});

test('a ponte do treino existe e o modo compacto fica por cima', async () => {
  const app = await electron.launch({ args: ['.', '--no-sandbox'] });
  const win = await app.firstWindow();
  await win.waitForLoadState();
  const api = await win.evaluate(() => {
    const sf6 = (window as unknown as { sf6?: { keyboard?: object; setCompact?: unknown } }).sf6;
    return { keyboard: Object.keys(sf6?.keyboard ?? {}).sort(), compact: typeof sf6?.setCompact };
  });
  expect(api).toEqual({ keyboard: ['onKey', 'start', 'stop'], compact: 'function' });

  await win.evaluate(() => (window as unknown as { sf6: { setCompact(on: boolean): Promise<void> } }).sf6.setCompact(true));
  const compact = await app.evaluate(({ BrowserWindow }) => {
    const w = BrowserWindow.getAllWindows()[0];
    return { top: w.isAlwaysOnTop(), width: w.getSize()[0] };
  });
  expect(compact.top).toBe(true);
  expect(compact.width).toBeLessThan(700);

  await win.evaluate(() => (window as unknown as { sf6: { setCompact(on: boolean): Promise<void> } }).sf6.setCompact(false));
  expect(await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].isAlwaysOnTop())).toBe(false);

  const started = await win.evaluate(() =>
    (window as unknown as { sf6: { keyboard: { start(c: string[]): Promise<{ ok: boolean }> } } }).sf6.keyboard.start(['KeyA']),
  );
  expect(typeof started.ok).toBe('boolean');
  await app.close();
});

