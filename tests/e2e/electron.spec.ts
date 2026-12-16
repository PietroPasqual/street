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

test('a tela Treino liga a leitura e a janela compacta entra e sai', async () => {
  const app = await electron.launch({ args: ['.', '--no-sandbox'] });
  const win = await app.firstWindow();
  const nav = (name: string) => win.getByRole('navigation').getByRole('button', { name, exact: true }).click();
  await nav('Treino');
  // sob Xvfb o leitor global costuma ligar; se não ligar, a tela avisa que depende do foco
  await expect(win.getByText(/Teclado: (lido em qualquer janela|só com esta janela em foco)/)).toBeVisible();

  await win.getByRole('button', { name: 'Janela compacta' }).click();
  await expect.poll(() => app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].isAlwaysOnTop())).toBe(true);
  await expect(win.getByRole('navigation')).toBeHidden();
  await expect(win.getByRole('status')).toBeVisible();

  await win.getByRole('button', { name: 'Janela compacta' }).click();
  await expect.poll(() => app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].isAlwaysOnTop())).toBe(false);
  await expect(win.getByRole('navigation')).toBeVisible();
  await app.close();
});

test('recarregar a página desliga a janela compacta e a leitura global; a ponte recusa listas abusivas', async () => {
  const app = await electron.launch({ args: ['.', '--no-sandbox'] });
  const win = await app.firstWindow();
  type Bridge = { sf6: { setCompact(on: boolean): Promise<void>; keyboard: { start(c: unknown): Promise<{ ok: boolean }> } } };
  await win.waitForLoadState();
  await win.evaluate(() => (window as unknown as Bridge).sf6.setCompact(true));
  await expect.poll(() => app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].isAlwaysOnTop())).toBe(true);
  await win.reload();
  await expect.poll(() => app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].isAlwaysOnTop())).toBe(false);

  const tooMany = Array.from({ length: 200 }, (_, i) => `Key${i}`);
  expect(await win.evaluate((c) => (window as unknown as Bridge).sf6.keyboard.start(c), tooMany)).toMatchObject({ ok: false });
  expect(await win.evaluate(() => (window as unknown as Bridge).sf6.keyboard.start(['Key A\n']))).toMatchObject({ ok: false });
  await app.close();
});

test('só o Treino mantém o app acordado em segundo plano', async () => {
  const app = await electron.launch({ args: ['.', '--no-sandbox'] });
  const win = await app.firstWindow();
  await win.waitForLoadState();
  const throttled = () => app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].webContents.getBackgroundThrottling());
  const nav = (name: string) => win.getByRole('navigation').getByRole('button', { name, exact: true }).click();
  expect(await throttled()).toBe(true);
  await nav('Treino');
  await expect.poll(throttled).toBe(false);
  await nav('Início');
  await expect.poll(throttled).toBe(true);
  await nav('Treino');
  await expect.poll(throttled).toBe(false);
  await win.reload();
  await win.waitForLoadState();
  await expect.poll(throttled).toBe(true);
  // só a janela do app pode pedir: um valor estranho não quebra nada
  await win.evaluate(() => (window as unknown as { sf6: { setBackgroundActive(on: unknown): Promise<void> } }).sf6.setBackgroundActive('sim'));
  await expect.poll(throttled).toBe(false);
  await app.close();
});
